import { expect, test } from '@playwright/test';

import { createAccount } from './account';
import { cli } from './cli';
import { totp } from './totp';

// Zone V3 (#122, okf/architecture/zones.md, Z1): the band on every kind of page of the V3
// build, in a real browser. Runs only in the V3 steps of the CI job "E2E (Playwright)" (`ZONE=v3`, V3 build); the
// complete list of pages is checked server-side by tests/zones_v3.rs.
// Admission (#158): only holders of the key zones.v3.enter get past the factor page; the generic organisation
// (seeder, idempotent) gives `roles:bootstrap` a root to grant the role "Administration" (every key) at.

const band = (page: import('@playwright/test').Page) => page.locator('[data-zone="v3"]');

test('sign-in, second factor, shell and error page show the band', async ({ page }) => {
    await page.goto('/login');
    await expect(band(page)).toHaveText('V3 – geschützter Bereich');

    const { email, password } = createAccount();
    cli(['db:seed', 'organisation', '--force']);
    cli(['roles:bootstrap', email]);
    const secret = /Secret: ([A-Z2-7]+)/.exec(cli(['zone:second-factor', email]))?.[1];
    expect(secret, 'the console prints the secret').toBeTruthy();

    await page.getByLabel('E-Mail-Adresse').fill(email);
    await page.getByLabel('Passwort').fill(password);
    await page.getByRole('button', { name: 'Anmelden' }).click();
    await expect(page).toHaveURL(/\/zone\/second-factor$/);
    await expect(band(page)).toBeVisible();

    await page.getByLabel('Sechsstelliger Code').fill(totp(secret!));
    await page.getByRole('button', { name: 'Bestätigen' }).click();
    await expect(page).toHaveURL(/\/$/);
    await expect(band(page)).toBeVisible();

    for (const path of ['/assigned', '/search?q=x', '/no-such-page']) {
        await page.goto(path);
        await expect(band(page), path).toBeVisible();
    }
});

test('an enrolled account without the key can only sign out', async ({ page }) => {
    const { email, password } = createAccount();
    cli(['zone:second-factor', email]);

    await page.goto('/login');
    await page.getByLabel('E-Mail-Adresse').fill(email);
    await page.getByLabel('Passwort').fill(password);
    await page.getByRole('button', { name: 'Anmelden' }).click();
    await expect(page).toHaveURL(/\/zone\/second-factor$/);
    await expect(band(page)).toBeVisible();
    await expect(page.getByRole('status')).toContainText('nicht freigeschaltet');
    await expect(page.getByLabel('Sechsstelliger Code')).toHaveCount(0);

    await page.goto('/assigned');
    await expect(page).toHaveURL(/\/zone\/second-factor$/);

    await page.getByRole('button', { name: 'Abmelden' }).click();
    await expect(page).toHaveURL(/\/login$/);
});
