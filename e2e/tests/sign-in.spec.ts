import { expect, test } from '@playwright/test';

import { email, password } from './account';

// These tests start as guests, without the session of the setup project.
test.use({ storageState: { cookies: [], origins: [] } });

test('guests land on the login page', async ({ page }) => {
    await page.goto('/');
    await expect(page).toHaveURL(/\/login$/);
    await expect(page.getByRole('heading', { name: 'Anmelden' })).toBeVisible();
});

test('a wrong password shows one message and keeps the guest out', async ({ page }) => {
    await page.goto('/login');
    await page.getByLabel('E-Mail-Adresse').fill('nobody@example.test');
    await page.getByLabel('Passwort').fill('not the password');
    await page.getByRole('button', { name: 'Anmelden' }).click();
    await expect(page.getByRole('alert')).toHaveText(
        'Anmeldung fehlgeschlagen. Bitte E-Mail-Adresse und Passwort prüfen.',
    );
    await expect(page).toHaveURL(/\/login$/);
});

test('a local account signs in and out', async ({ page }) => {
    expect(password, 'set E2E_PASSWORD to the e2e account password').not.toBe('');
    await page.goto('/login');
    await page.getByLabel('E-Mail-Adresse').fill(email);
    await page.getByLabel('Passwort').fill(password);
    await page.getByRole('button', { name: 'Anmelden' }).click();
    await expect(page).not.toHaveURL(/\/login$/);

    // The sign-out entry is in the shell's navigation (issue #15).
    if ((page.viewportSize()?.width ?? 0) < 768) await page.getByRole('button', { name: 'Menü' }).click();
    await page.getByRole('button', { name: 'Abmelden' }).click();
    await expect(page).toHaveURL(/\/login$/);

    await page.goto('/');
    await expect(page).toHaveURL(/\/login$/);
});
