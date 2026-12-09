import { execFileSync } from 'node:child_process';
import { randomBytes } from 'node:crypto';
import { mkdirSync, rmSync, writeFileSync } from 'node:fs';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

import AxeBuilder from '@axe-core/playwright';
import { type Browser, type Page } from '@playwright/test';

import { cli } from './cli';
import { expect, test } from './fixtures';

// Acceptance criterion of issue #116 (SEC-06): a user flags an artifact
// "möglicherweise V4", it disappears for another user, the reviewer sees it
// and lowers it, then it is visible again. Organisation units are the
// artifact type; the reviewer (administration) creates a fresh unit per run,
// so no other spec ever sees it hidden.

const here = dirname(fileURLToPath(import.meta.url));
const root = resolve(here, '../..');
const auth = resolve(here, '../.auth');

interface Unit {
    id: number;
    name: string;
    parent_id: number | null;
    kind_id: number;
}

/** A further local account through `user:create`, as account.ts does for the e2e account. */
function newAccount(name: string): { email: string; password: string } {
    const email = `e2e-${name.toLowerCase()}-${randomBytes(6).toString('hex')}@example.test`;
    const password = randomBytes(18).toString('hex');
    mkdirSync(auth, { recursive: true });
    const file = join(auth, `password-${randomBytes(4).toString('hex')}`);
    writeFileSync(file, password, { mode: 0o600 });
    try {
        const bin = process.env.ULB_BIN ?? join(root, 'target/debug/ulb-better-erp');
        execFileSync(bin, ['user:create', email, name, '--kind', 'staff', '--password-file', file], {
            cwd: root,
            stdio: 'pipe',
        });
    } finally {
        rmSync(file, { force: true });
    }
    return { email, password };
}

async function signIn(browser: Browser, baseURL: string | undefined, account: { email: string; password: string }) {
    const context = await browser.newContext({ storageState: undefined, baseURL });
    const page = await context.newPage();
    await page.goto('/login');
    await page.getByLabel('E-Mail-Adresse').fill(account.email);
    await page.getByLabel('Passwort').fill(account.password);
    await page.getByRole('button', { name: 'Anmelden' }).click();
    await expect(page).not.toHaveURL(/\/login$/);
    return page;
}

/** A new unit below the root, created by `page`'s account through the same command MCP uses. */
async function newUnit(page: Page, name: string): Promise<Unit> {
    const chart = await page.request.get('/api/org/units', { headers: { accept: 'application/json' } });
    const units = (await chart.json()) as Unit[];
    const root = units.find((candidate) => candidate.parent_id === null)!;
    const token = (await page.context().cookies()).find((cookie) => cookie.name === 'XSRF-TOKEN')?.value ?? '';
    const response = await page.request.post('/api/org/units', {
        data: { parent_id: root.id, kind_id: units.find((u) => u.name === 'Stabsreferat')!.kind_id, name },
        headers: { 'X-XSRF-TOKEN': decodeURIComponent(token), Accept: 'application/json' },
    });
    expect(response.status(), await response.text()).toBe(201);
    return (await response.json()) as Unit;
}

async function expectAccessible(page: Page) {
    const results = await new AxeBuilder({ page }).withTags(['wcag2a', 'wcag2aa', 'wcag21a', 'wcag21aa']).analyze();
    expect(results.violations).toEqual([]);
}

test.beforeAll(() => {
    cli(['db:seed', 'organisation']);
});

test('a flagged artifact disappears for others until the reviewer lowers it', async ({ page, browser }, testInfo) => {
    const baseURL = testInfo.project.use.baseURL;
    const other = await signIn(browser, baseURL, newAccount('Andere'));
    const reviewerAccount = newAccount('Pruefung');
    cli(['roles:bootstrap', reviewerAccount.email]);
    const reviewer = await signIn(browser, baseURL, reviewerAccount);
    const target = await newUnit(reviewer, `Prüfeinheit ${testInfo.project.name} ${randomBytes(3).toString('hex')}`);
    const ref = `ORG-${target.id}`;

    await other.goto(`/references/${ref}`);
    await expect(other.getByRole('heading', { level: 1 })).toHaveText(`${ref} ${target.name}`);

    // The flagging user: first click explains, the second flags; the page is gone for them too.
    await page.goto(`/references/${ref}`);
    await page.getByRole('button', { name: 'möglicherweise V4' }).click();
    await expect(page.getByText('Dann markieren Sie ihn.', { exact: false })).toBeVisible();
    await expectAccessible(page);
    await page.getByRole('button', { name: 'Markieren und ausblenden' }).click();
    await expect(page).toHaveURL(/\/$/);
    await expect(page.getByRole('status')).toContainText('Der Eintrag ist ausgeblendet');
    expect((await page.goto(`/references/${ref}`))?.status()).toBe(404);

    // Another user no longer sees it, neither the page nor the chart.
    expect((await other.goto(`/references/${ref}`))?.status()).toBe(404);
    const chart = await other.request.get('/api/org/units', { headers: { accept: 'application/json' } });
    expect(((await chart.json()) as Unit[]).map((u) => u.id)).not.toContain(target.id);

    // The reviewer sees it in the review list and lowers it to V2.
    await reviewer.goto('/v4-flags');
    const list = reviewer.getByRole('list', { name: 'Prüfung „möglicherweise V4“' });
    await expect(list.getByRole('button', { name: `Kurzinfo zu ${ref} öffnen` })).toBeVisible();
    await expectAccessible(reviewer);
    await reviewer.getByRole('button', { name: `${ref} auf V2 senken` }).click();
    await expect(reviewer.getByRole('button', { name: `${ref} auf V2 senken` })).toHaveCount(0);

    // Visible again for the other user.
    await other.goto(`/references/${ref}`);
    await expect(other.getByRole('heading', { level: 1 })).toHaveText(`${ref} ${target.name}`);

    await other.context().close();
    await reviewer.context().close();
});
