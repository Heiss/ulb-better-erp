import { expect, test as setup } from '@playwright/test';

import { signedIn } from '../playwright.config';
import { createAccount } from './account';

setup('sign in with a new e2e account', async ({ page }) => {
    const { email, password } = createAccount();
    await page.goto('/login');
    await page.getByLabel('E-Mail-Adresse').fill(email);
    await page.getByLabel('Passwort').fill(password);
    await page.getByRole('button', { name: 'Anmelden' }).click();
    await expect(page).not.toHaveURL(/\/login$/);
    await page.context().storageState({ path: signedIn });
});
