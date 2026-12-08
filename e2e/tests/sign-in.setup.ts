import { expect, test as setup } from '@playwright/test';

import { signedIn } from '../playwright.config';
import { email, password } from './account';

setup('sign in with the e2e account', async ({ page }) => {
    expect(password, 'set E2E_PASSWORD to the e2e account password').not.toBe('');
    await page.goto('/login');
    await page.getByLabel('E-Mail-Adresse').fill(email);
    await page.getByLabel('Passwort').fill(password);
    await page.getByRole('button', { name: 'Anmelden' }).click();
    await expect(page).not.toHaveURL(/\/login$/);
    await page.context().storageState({ path: signedIn });
});
