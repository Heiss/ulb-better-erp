import { expect, test } from '@playwright/test';

// The CI job creates this local account with `user:create` (issue #8).
const email = process.env.E2E_EMAIL ?? 'e2e@example.test';
const password = process.env.E2E_PASSWORD ?? 'e2e-password-123';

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
    await page.goto('/login');
    await page.getByLabel('E-Mail-Adresse').fill(email);
    await page.getByLabel('Passwort').fill(password);
    await page.getByRole('button', { name: 'Anmelden' }).click();
    await expect(page).not.toHaveURL(/\/login$/);

    // The shell's sign-out entry comes with issue #15; until then the test
    // posts like the page would, with the CSRF token from the cookie.
    const status = await page.evaluate(async () => {
        const cookie = document.cookie.split('; ').find((entry) => entry.startsWith('XSRF-TOKEN='));
        const token = decodeURIComponent(cookie?.split('=')[1] ?? '');
        const response = await fetch('/logout', { method: 'POST', headers: { 'X-XSRF-TOKEN': token } });
        return response.status;
    });
    expect(status).toBe(200);

    await page.goto('/');
    await expect(page).toHaveURL(/\/login$/);
});
