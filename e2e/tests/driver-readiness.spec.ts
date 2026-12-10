import { readFileSync, readdirSync } from 'node:fs';
import { type AddressInfo } from 'node:net';
import { createServer, type Server } from 'node:http';
import { basename, dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';

import { Driver } from '../driver/actors';
import { expect, test } from './fixtures';

// The driver knows a page is ready from signals, never from a clock (okf/ai-control/ui-bridge.md,
// "Readiness"). A fixed 5 s wait for the bridge failed once under two CI workers and reported
// "not a test-env build" for a page that had simply not loaded; the real cause was lost.

const here = dirname(fileURLToPath(import.meta.url));
const self = basename(fileURLToPath(import.meta.url));

// Test budgets are allowed: they bound a whole test, they are not a wait for the app.
const budget = /test\.describe\.configure\(|test\.setTimeout\(/;
const clockWaits: [RegExp, string][] = [
    [/\btimeout\s*:/, 'a fixed timeout option'],
    [/waitForTimeout\s*\(/, 'a sleep'],
    [/(?<![.\w])setTimeout\s*\(/, 'a timer'],
    [/\.catch\(\s*\(\s*\)\s*=>/, 'a catch that drops the cause'],
    [/\bcatch\s*\{/, 'a catch that drops the cause'],
];

test('the driver and the specs wait on signals, never on a clock, and never drop a cause', () => {
    const files = ['../driver', '.'].flatMap((dir) =>
        readdirSync(join(here, dir))
            .filter((file) => file.endsWith('.ts') && file !== self)
            .map((file) => join(here, dir, file)),
    );
    expect(files.length).toBeGreaterThan(10);
    const found: string[] = [];
    for (const file of files) {
        readFileSync(file, 'utf8')
            .split('\n')
            .forEach((line, index) => {
                if (budget.test(line)) return;
                for (const [pattern, what] of clockWaits)
                    if (pattern.test(line)) found.push(`${basename(file)}:${index + 1}: ${what}: ${line.trim()}`);
            });
    }
    expect(found).toEqual([]);
});

test('the real app has its bridge as soon as the login page has loaded', async ({ browser, baseURL }) => {
    const context = await browser.newContext({ baseURL, storageState: { cookies: [], origins: [] } });
    try {
        const page = await context.newPage();
        await page.goto('/login', { waitUntil: 'load' });
        // No wait: the contract awaitBridge relies on (app.tsx installs it before `load`).
        expect(await page.evaluate(() => '__ulbUi' in window)).toBe(true);
    } finally {
        await context.close();
    }
});

// A stand-in app on loopback: each path is one way a page can fail to become drivable.
const STATE = { page: { component: 'Stub', url: '/', title: 'Stub' }, user: null, zone: null, busy: false };
const BRIDGE = `window.__ulbUi = { schema: 1, waitIdle: async () => true,
    state: () => (${JSON.stringify(STATE)}) };`;
const page = (script: string) => `<!DOCTYPE html><html><head><title>Stub</title>
    <script type="module" src="${script}"></script></head><body></body></html>`;

// Slow enough that any fixed wait shorter than it would have failed; the driver must not care.
const SLOW_SCRIPT_MS = 6_000;

type Kind = 'ready' | 'slow' | 'release' | 'error' | 'broken';

/** Serves `/login` the way `kind` says, on a free loopback port (the driver drives loopback only). */
async function stubApp(kind: Kind): Promise<{ base: string; server: Server }> {
    const server = createServer((request, response) => {
        const send = (status: number, type: string, body: string) => {
            response.writeHead(status, { 'content-type': type });
            response.end(body);
        };
        switch (request.url) {
            case '/login':
                if (kind === 'error') return send(500, 'text/html', '<h1>Server Error</h1>');
                return send(200, 'text/html', page(kind === 'release' ? '/plain.js' : '/bridge.js'));
            case '/favicon.ico':
                return send(204, 'image/x-icon', '');
            case '/plain.js':
                return send(200, 'text/javascript', 'document.title = "App";');
            case '/bridge.js':
                if (kind === 'broken') return send(404, 'text/plain', 'not found');
                if (kind === 'slow') {
                    setTimeout(() => send(200, 'text/javascript', BRIDGE), SLOW_SCRIPT_MS);
                    return;
                }
                return send(200, 'text/javascript', BRIDGE);
            default:
                return send(404, 'text/plain', 'not found');
        }
    });
    await new Promise<void>((done) => server.listen(0, '127.0.0.1', done));
    return { base: `http://127.0.0.1:${(server.address() as AddressInfo).port}`, server };
}

for (const [kind, outcome] of [
    ['ready', null],
    ['slow', null],
    ['release', /no UI bridge: not a test-env build/],
    ['error', /answered HTTP 500 for .*\/login/],
    ['broken', /did not load \(console: Failed to load resource.*404/],
] as const) {
    test(`actor_open on a ${kind} page ${outcome === null ? 'opens' : 'names the cause'}`, async ({
        browserName,
    }, testInfo) => {
        test.skip(
            browserName !== 'chromium' || testInfo.project.name !== 'desktop',
            'the driver opens its own browser',
        );
        test.setTimeout(SLOW_SCRIPT_MS + 30_000);
        const { base, server } = await stubApp(kind);
        const driver = new Driver(base, `test-readiness-${testInfo.testId}`);
        try {
            const opened = driver.open('guest', 'desktop');
            if (outcome === null) expect((await opened).state.page.component).toBe('Stub');
            else await expect(opened).rejects.toThrow(outcome);
        } finally {
            await driver.shutdown();
            await new Promise((done) => server.close(done));
        }
    });
}
