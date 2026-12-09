import { expect, test } from './fixtures';

// Zone N (#122): no page shows the band of zone V3; its V3 counterpart is zone-band.v3.ts.

test('no band on shell pages and the error page', async ({ page }) => {
    for (const path of ['/', '/no-such-page']) {
        await page.goto(path);
        await expect(page.locator('main').first()).toBeVisible();
        await expect(page.locator('[data-zone="v3"]'), path).toHaveCount(0);
    }
});

test.describe('signed out', () => {
    test.use({ storageState: { cookies: [], origins: [] } });

    test('no band on the sign-in page', async ({ page }) => {
        await page.goto('/login');
        await expect(page.getByRole('button', { name: 'Anmelden' })).toBeVisible();
        await expect(page.locator('[data-zone="v3"]')).toHaveCount(0);
    });
});
