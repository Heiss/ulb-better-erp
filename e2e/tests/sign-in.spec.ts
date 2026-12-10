import { account } from './account';
import { expect, test } from './fixtures';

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
    const message = 'Anmeldung fehlgeschlagen. Bitte E-Mail-Adresse und Passwort prüfen.';
    await expect(page.getByRole('alert')).toHaveText(message);
    // DS-FRM-02 (#228): the invalid field names the message, so a screen reader on it hears why.
    const email = page.getByRole('textbox', { name: 'E-Mail-Adresse' });
    await expect(email).toHaveAttribute('aria-invalid', 'true');
    await expect(email).toHaveAccessibleDescription(message);
    await expect(page).toHaveURL(/\/login$/);
});

test('a local account signs in and out', async ({ page }) => {
    const { email, password } = account();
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
