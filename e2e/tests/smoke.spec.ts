import { expect, test } from '@playwright/test';

test('health route answers', async ({ request }) => {
    const response = await request.get('/up');
    expect(response.status()).toBe(200);
});

test('start page renders without script errors or foreign hosts', async ({ page, baseURL }) => {
    const errors: string[] = [];
    const foreign: string[] = [];
    const origin = new URL(baseURL ?? '').origin;
    page.on('request', (request) => {
        const url = new URL(request.url());
        if (url.protocol.startsWith('http') && url.origin !== origin) foreign.push(url.href);
    });
    page.on('pageerror', (error) => errors.push(error.message));
    page.on('console', (message) => {
        if (message.type() === 'error') errors.push(message.text());
    });
    const response = await page.goto('/');
    expect(response?.status()).toBe(200);
    await expect(page.locator('#app')).not.toBeEmpty();
    expect(errors).toEqual([]);
    expect(foreign).toEqual([]);
});
