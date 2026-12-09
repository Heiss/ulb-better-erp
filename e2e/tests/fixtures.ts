import { mkdirSync } from 'node:fs';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

import { expect, test as base } from '@playwright/test';

import { account } from './account';

// One session per worker (okf/ops/testing.md, "E2E isolation"). The setup
// project creates one e2e account; every worker signs that account in on its
// own, so parallel workers never share a session. A shared session lost
// flashed validation errors to the other worker's next page load: a form
// error then never showed (references.spec.ts, PR 144, 1 in 20 local runs).
// Specs import `test` from here; a lint rule refuses it from @playwright/test.

const auth = resolve(dirname(fileURLToPath(import.meta.url)), '../.auth');

export const test = base.extend<object, { workerStorageState: string }>({
    storageState: ({ workerStorageState }, use) => use(workerStorageState),
    workerStorageState: [
        async ({ browser }, use, workerInfo) => {
            const file = join(auth, `session-${workerInfo.project.name}-${workerInfo.parallelIndex}.json`);
            mkdirSync(auth, { recursive: true });
            const page = await browser.newPage({
                storageState: undefined,
                baseURL: workerInfo.project.use.baseURL,
            });
            const { email, password } = account();
            await page.goto('/login');
            await page.getByLabel('E-Mail-Adresse').fill(email);
            await page.getByLabel('Passwort').fill(password);
            await page.getByRole('button', { name: 'Anmelden' }).click();
            await expect(page).not.toHaveURL(/\/login$/);
            await page.context().storageState({ path: file });
            await page.close();
            await use(file);
        },
        { scope: 'worker' },
    ],
});

export { expect };
