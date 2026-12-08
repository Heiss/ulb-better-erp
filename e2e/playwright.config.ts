import { defineConfig, devices } from '@playwright/test';

// The app is started by the CI job (or by hand: `cargo run` at the root)
// before the tests run; BASE_URL points at it.
const executablePath = process.env.PW_CHROMIUM_PATH;

export default defineConfig({
    testDir: './tests',
    forbidOnly: !!process.env.CI,
    retries: 0,
    timeout: 30_000,
    globalTimeout: 5 * 60_000,
    reporter: process.env.CI ? [['github'], ['html', { open: 'never' }]] : 'list',
    use: {
        baseURL: process.env.BASE_URL ?? 'http://127.0.0.1:8000',
        trace: 'off',
        launchOptions: executablePath ? { executablePath } : {},
    },
    projects: [
        { name: 'desktop', use: { ...devices['Desktop Chrome'] } },
        { name: 'phone', use: { ...devices['Pixel 7'] } },
    ],
});
