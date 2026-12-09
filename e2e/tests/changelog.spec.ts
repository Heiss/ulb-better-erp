import AxeBuilder from '@axe-core/playwright';
import { type Page } from '@playwright/test';

import { expect, test } from './fixtures';

// Acceptance criteria of issue #175 a user can see (CHG-02, CHG-03, CHG-05,
// CHG-06): "Änderungen" in the navigation with a dot until opened, versions
// with Neu / Geändert / Behoben, every entry with its reason. The E2E build is
// not a release, so the coming version from changes/ comes first.

async function navigation(page: Page) {
    if ((page.viewportSize()?.width ?? 0) < 768) await page.getByRole('button', { name: 'Menü' }).click();
    return page.getByRole('navigation', { name: 'Hauptnavigation' });
}

test('the changelog shows what changed and why', async ({ page }) => {
    await page.goto('/');
    const nav = await navigation(page);
    await nav.getByRole('link', { name: /^Änderungen/ }).click();
    await expect(page).toHaveURL(/\/aenderungen$/);
    await expect(page.getByRole('heading', { level: 1 })).toHaveText('Änderungen');
    await expect(page.getByText('Diese Installation ist ein Entwicklungsstand')).toBeVisible();

    const coming = page.getByRole('region', { name: 'Noch nicht veröffentlicht' });
    await expect(coming).toBeVisible();
    await expect(coming.getByRole('heading', { level: 3, name: 'Neu' })).toBeVisible();
    const items = coming.getByRole('listitem');
    const count = await items.count();
    expect(count).toBeGreaterThan(0);
    // Every entry says why (CHG-01, CHG-03).
    await expect(coming.getByText('Warum:')).toHaveCount(count);

    const results = await new AxeBuilder({ page }).analyze();
    expect(results.violations).toEqual([]);
});

test('a dot marks the entry until the changelog was opened on this device', async ({ page }) => {
    await page.goto('/');
    await page.evaluate(() => window.localStorage.removeItem('ulb.changelog.seen'));
    await page.reload();
    let nav = await navigation(page);
    const link = nav.getByRole('link', { name: /^Änderungen/ });
    await expect(link).toHaveAccessibleName('Änderungen Neue Einträge');
    await link.click();
    await expect(page).toHaveURL(/\/aenderungen$/);

    await page.goto('/');
    nav = await navigation(page);
    await expect(nav.getByRole('link', { name: /^Änderungen/ })).toHaveAccessibleName('Änderungen');
});
