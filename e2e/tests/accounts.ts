import { execFileSync } from 'node:child_process';
import { randomBytes } from 'node:crypto';
import { mkdirSync, rmSync, writeFileSync } from 'node:fs';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

import { type Browser } from '@playwright/test';

import { expect } from './fixtures';

// Further accounts for specs that need a second person (#116, #52), beside the e2e account of account.ts.

const here = dirname(fileURLToPath(import.meta.url));
const root = resolve(here, '../..');
const auth = resolve(here, '../.auth');

/** A further local account through `user:create`, as account.ts does for the e2e account. */
export function newAccount(name: string): { email: string; password: string } {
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

export async function signIn(
    browser: Browser,
    baseURL: string | undefined,
    account: { email: string; password: string },
) {
    const context = await browser.newContext({ storageState: undefined, baseURL });
    const page = await context.newPage();
    await page.goto('/login');
    await page.getByLabel('E-Mail-Adresse').fill(account.email);
    await page.getByLabel('Passwort').fill(account.password);
    await page.getByRole('button', { name: 'Anmelden' }).click();
    await expect(page).not.toHaveURL(/\/login$/);
    return page;
}
