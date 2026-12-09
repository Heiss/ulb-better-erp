import { appendFileSync, mkdirSync } from 'node:fs';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

import { type Browser, type BrowserContext, chromium, devices, type Page } from '@playwright/test';

import { createAccount } from './accounts.ts';
import { fill, type Outcome, press, uiState, type UiState } from './bridge.ts';
import { checkBaseUrl, resolvePath } from './target.ts';

// Actors of the MCP driver (issue #190): one browser context each. Interaction goes only through
// the UI bridge; Playwright hosts the browser and takes screenshots (AIC-03, AIC-04).

export type Persona = 'guest' | 'staff';
export type Device = 'desktop' | 'phone';

interface Actor {
    id: string;
    persona: Persona;
    context: BrowserContext;
    page: Page;
    problems: string[];
}

const here = dirname(fileURLToPath(import.meta.url));

export class Driver {
    // The promise, not the browser: parallel opens must share one launch, or a second browser leaks
    // and keeps the process alive.
    private browser: Promise<Browser> | undefined;
    private readonly actors = new Map<string, Actor>();
    private next = 1;
    readonly base: URL;
    readonly journal: string;

    constructor(
        baseUrl = process.env.BASE_URL ?? 'http://127.0.0.1:8000',
        runId = new Date().toISOString().replace(/[:.]/g, '-'),
    ) {
        this.base = checkBaseUrl(baseUrl);
        this.journal = join(resolve(here, '../runs'), runId, 'journal.jsonl');
    }

    /** Browsers launched so far; one per driver (tests/scenarios.spec.ts). */
    launches = 0;

    private launch(): Promise<Browser> {
        const executablePath = process.env.PW_CHROMIUM_PATH;
        if (this.browser === undefined) this.launches++;
        this.browser ??= chromium.launch({
            headless: process.env.ULB_DRIVER_HEADED !== '1',
            ...(executablePath ? { executablePath } : {}),
        });
        return this.browser;
    }

    private actor(id: string): Actor {
        const actor = this.actors.get(id);
        if (actor === undefined) throw new Error(`unknown actor "${id}"; open one with actor_open`);
        return actor;
    }

    private log(
        tool: string,
        actor: string | null,
        args: unknown,
        outcome: { ok: boolean; refused?: string; page?: string },
    ) {
        mkdirSync(dirname(this.journal), { recursive: true });
        appendFileSync(
            this.journal,
            `${JSON.stringify({ at: new Date().toISOString(), tool, actor, args, outcome })}\n`,
        );
    }

    async open(persona: Persona, device: Device): Promise<{ actor: string; state: UiState }> {
        const browser = await this.launch();
        const context = await browser.newContext({
            ...(device === 'phone' ? devices['Pixel 7'] : devices['Desktop Chrome']),
            baseURL: this.base.href,
            // Explicitly empty: inside a Playwright test run, contexts would otherwise inherit the
            // project's signed-in storage state, and a guest would not be a guest.
            storageState: { cookies: [], origins: [] },
        });
        const page = await context.newPage();
        const problems: string[] = [];
        page.on('console', (message) => {
            if (message.type() === 'error') problems.push(`console: ${message.text()}`);
        });
        page.on('pageerror', (error) => problems.push(`page error: ${error.message}`));
        page.on('requestfailed', (request) => problems.push(`request failed: ${request.method()} ${request.url()}`));
        page.on('response', (response) => {
            if (response.status() >= 500)
                problems.push(`HTTP ${response.status()}: ${response.request().method()} ${response.url()}`);
        });
        const id = `actor-${this.next++}`;
        const actor: Actor = { id, persona, context, page, problems };
        this.actors.set(id, actor);
        try {
            await page.goto(resolvePath(this.base, '/login'));
            // The bridge is the attestation of a test-env build: without it the driver refuses.
            await page
                .waitForFunction(() => (window as unknown as { __ulbUi?: unknown }).__ulbUi !== undefined, null, {
                    timeout: 5_000,
                })
                .catch(() => {
                    throw new Error(
                        'the app has no UI bridge: not a test-env build (VITE_TEST_ENV=1), refusing to drive it',
                    );
                });
            if (persona === 'staff') {
                const account = createAccount('driver');
                await fill(page, 'login.email', account.email);
                await fill(page, 'login.password', account.password);
                const signedIn = await press(page, 'login.submit');
                if (signedIn.state.user === null) throw new Error('sign-in of the new staff account failed');
            }
        } catch (error) {
            await this.close(id);
            throw error;
        }
        const state = await uiState(page);
        this.log('actor_open', id, { persona, device }, { ok: true, page: state.page.component });
        return { actor: id, state };
    }

    async close(id: string): Promise<void> {
        const actor = this.actor(id);
        this.actors.delete(id);
        await actor.context.close();
        this.log('actor_close', id, {}, { ok: true });
    }

    async state(id: string): Promise<UiState> {
        return uiState(this.actor(id).page);
    }

    async press(id: string, action: string): Promise<Outcome> {
        const outcome = await press(this.actor(id).page, action);
        this.log(
            'ui_press',
            id,
            { action },
            { ok: outcome.ok, refused: outcome.refused, page: outcome.state.page.component },
        );
        return outcome;
    }

    async fill(id: string, field: string, value: string): Promise<Outcome> {
        const actor = this.actor(id);
        const type = (await uiState(actor.page)).fields.find((entry) => entry.id === field)?.type;
        const outcome = await fill(actor.page, field, value);
        // Password values never enter the journal; a replay of such a step needs a new account.
        this.log(
            'ui_fill',
            id,
            { field, value: type === 'password' ? '<redacted>' : value },
            {
                ok: outcome.ok,
                refused: outcome.refused,
                page: outcome.state.page.component,
            },
        );
        return outcome;
    }

    async navigate(id: string, path: string): Promise<UiState> {
        const actor = this.actor(id);
        await actor.page.goto(resolvePath(this.base, path));
        const state = await uiState(actor.page);
        this.log('ui_navigate', id, { path }, { ok: true, page: state.page.component });
        return state;
    }

    async screenshot(id: string, fullPage: boolean): Promise<Buffer> {
        return this.actor(id).page.screenshot({ fullPage });
    }

    problems(id: string): string[] {
        const actor = this.actor(id);
        return actor.problems.splice(0);
    }

    async shutdown(): Promise<void> {
        for (const id of this.actors.keys()) await this.close(id);
        const browser = this.browser;
        this.browser = undefined;
        await (await browser)?.close();
    }
}
