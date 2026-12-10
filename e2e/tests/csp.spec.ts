import { CSP_VIOLATION, expect, test } from './fixtures';

// Issue #272: pages carry the strict Content-Security-Policy, the browser
// blocks an inline script under it, and the console message it logs is the
// one the CSP guard of fixtures.ts fails every other test on. Its own context,
// so the guard of this test does not see the violation it provokes.

test('the strict policy blocks an inline script and the guard sees it', async ({ browser, baseURL }) => {
    const context = await browser.newContext({ baseURL });
    const page = await context.newPage();
    const messages: string[] = [];
    page.on('console', (message) => messages.push(message.text()));

    const response = await page.goto('/login');
    const policy = response?.headers()['content-security-policy'] ?? '';
    expect(policy).toContain("script-src 'self'");
    expect(policy).toContain("style-src 'self'");

    await page.evaluate(() => {
        const script = document.createElement('script');
        script.textContent = 'document.body.dataset.inline = "ran"';
        document.head.append(script);
    });
    await expect(page.locator('body')).not.toHaveAttribute('data-inline', 'ran');
    await expect.poll(() => messages.some((message) => CSP_VIOLATION.test(message))).toBe(true);
    await context.close();
});
