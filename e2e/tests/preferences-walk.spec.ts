import { type Browser, type BrowserContextOptions, type Page, type TestInfo } from '@playwright/test';

import { expect, test } from './fixtures';
import { serverPagePaths } from './pages';

// Preference walk of the design system (#239; okf/design/standards.md): the
// user's own settings on every page the server lists, signed in and out,
// desktop and phone. DS-A11Y-07 forced colours keep a visible focus outline
// (2.4.7); DS-MOT-02 reduced motion leaves no transition or animation running
// (2.3.3); DS-A11Y-08 text spacing (1.4.12) clips no control and makes none
// overlap, and both phone orientations show the page (1.3.4); DS-THM-03 the
// dark theme sets the dark colour scheme.

const paths = serverPagePaths();

/** Spacing of WCAG 1.4.12, as the W3C bookmarklet sets it. */
const TEXT_SPACING = `* { line-height: 1.5 !important; letter-spacing: 0.12em !important; word-spacing: 0.16em !important; }
p { margin-bottom: 2em !important; }`;

function contextOptions(info: TestInfo, storageState: BrowserContextOptions['storageState']): BrowserContextOptions {
    const { baseURL, viewport, userAgent, deviceScaleFactor, isMobile, hasTouch } = info.project.use;
    return { baseURL, viewport, userAgent, deviceScaleFactor, isMobile, hasTouch, storageState };
}

/** Opens each page path that answers as a page (no redirect, HTML) and runs `check` on it. */
async function walk(
    browser: Browser,
    options: BrowserContextOptions,
    check: (page: Page, path: string) => Promise<string[]>,
    theme = 'light',
) {
    const context = await browser.newContext(options);
    await context.addInitScript((value) => window.localStorage.setItem('ulb.theme', value), theme);
    const page = await context.newPage();
    const problems: string[] = [];
    for (const path of paths) {
        const response = await page.goto(path);
        if (
            !(response?.headers()['content-type'] ?? '').startsWith('text/html') ||
            new URL(page.url()).pathname !== path
        )
            continue;
        problems.push(...(await check(page, path)));
    }
    await context.close();
    return problems;
}

/** Tabs through the page; for each focused registered control, its outline style and width. */
async function focusOutlines(page: Page) {
    await page.evaluate(() => {
        document.body.tabIndex = -1;
        document.body.focus();
        document.body.removeAttribute('tabindex');
    });
    const seen: { id: string; style: string; width: number }[] = [];
    for (let i = 0; i < 60; i++) {
        await page.keyboard.press('Tab');
        const focused = await page.evaluate(() => {
            const element = document.activeElement as HTMLElement | null;
            const id = element?.closest<HTMLElement>('[data-ui-id]')?.dataset.uiId;
            if (!element || !id) return null;
            const style = getComputedStyle(element);
            return { id, style: style.outlineStyle, width: parseFloat(style.outlineWidth) };
        });
        if (focused === null) continue;
        if (seen.some((entry) => entry.id === focused.id)) break;
        seen.push(focused);
    }
    return seen;
}

for (const visitor of ['signed in', 'signed out'] as const) {
    test.describe(visitor, () => {
        if (visitor === 'signed out') test.use({ storageState: { cookies: [], origins: [] } });

        test('DS-A11Y-07 forced colours keep a visible focus outline', async ({ browser, storageState }, info) => {
            const problems = await walk(
                browser,
                { ...contextOptions(info, storageState), forcedColors: 'active' },
                async (page, path) =>
                    (await focusOutlines(page))
                        .filter((focus) => focus.style === 'none' || focus.width <= 0)
                        .map(
                            (focus) =>
                                `${path} ${info.project.name}: ${focus.id} has no outline in forced colours (${focus.style} ${focus.width}px)`,
                        ),
            );
            expect(problems).toEqual([]);
        });

        test('DS-MOT-02 reduced motion leaves no transition or animation', async ({ browser, storageState }, info) => {
            const problems = await walk(
                browser,
                { ...contextOptions(info, storageState), reducedMotion: 'reduce' },
                async (page, path) => {
                    const moving = await page.evaluate(() => {
                        const seconds = (value: string) =>
                            Math.max(
                                ...value
                                    .split(',')
                                    .map((part) =>
                                        part.trim().endsWith('ms') ? parseFloat(part) / 1000 : parseFloat(part),
                                    ),
                            );
                        return [...document.querySelectorAll<HTMLElement>('*')]
                            .filter((element) => {
                                const style = getComputedStyle(element);
                                return (
                                    seconds(style.transitionDuration) > 0.001 ||
                                    seconds(style.animationDuration) > 0.001
                                );
                            })
                            .map((element) => element.dataset.uiId ?? element.tagName.toLowerCase());
                    });
                    return moving.map(
                        (element) => `${path} ${info.project.name}: ${element} still moves with reduced motion`,
                    );
                },
            );
            expect(problems).toEqual([]);
        });

        test('DS-A11Y-08 text spacing clips no control and makes none overlap', async ({
            browser,
            storageState,
        }, info) => {
            // The spacing is a user stylesheet (bookmarklet, browser extension), which the page's
            // Content-Security-Policy does not govern; an injected <style> it would refuse (#272).
            const options = { ...contextOptions(info, storageState), bypassCSP: true };
            const problems = await walk(browser, options, async (page, path) => {
                await page.addStyleTag({ content: TEXT_SPACING });
                const found = await page.evaluate(() => {
                    const controls = [...document.querySelectorAll<HTMLElement>('[data-ui-id]')].filter(
                        (element) => element.getClientRects().length > 0,
                    );
                    const issues: string[] = [];
                    for (const element of controls) {
                        const style = getComputedStyle(element);
                        const clips =
                            style.overflowX !== 'visible' ||
                            style.overflowY !== 'visible' ||
                            style.textOverflow === 'ellipsis';
                        if (
                            clips &&
                            (element.scrollWidth > element.clientWidth + 1 ||
                                element.scrollHeight > element.clientHeight + 1)
                        ) {
                            issues.push(`${element.dataset.uiId} clips its text`);
                        }
                    }
                    const boxes = controls.map((element) => ({
                        id: element.dataset.uiId!,
                        box: element.getBoundingClientRect(),
                        element,
                    }));
                    for (let a = 0; a < boxes.length; a++) {
                        for (let b = a + 1; b < boxes.length; b++) {
                            const [one, two] = [boxes[a]!, boxes[b]!];
                            if (one.element.contains(two.element) || two.element.contains(one.element)) continue;
                            const x = Math.min(one.box.right, two.box.right) - Math.max(one.box.left, two.box.left);
                            const y = Math.min(one.box.bottom, two.box.bottom) - Math.max(one.box.top, two.box.top);
                            if (x > 1 && y > 1) issues.push(`${one.id} overlaps ${two.id}`);
                        }
                    }
                    if (document.documentElement.scrollWidth > document.documentElement.clientWidth)
                        issues.push('page scrolls sideways');
                    return issues;
                });
                return found.map((issue) => `${path} ${info.project.name}: ${issue}`);
            });
            expect(problems).toEqual([]);
        });

        test('DS-A11Y-08 portrait and landscape both show the page', async ({ browser, storageState }, info) => {
            const options = contextOptions(info, storageState);
            const { width, height } = options.viewport ?? { width: 1280, height: 720 };
            const problems: string[] = [];
            for (const viewport of [
                { width: Math.min(width, height), height: Math.max(width, height) },
                { width: Math.max(width, height), height: Math.min(width, height) },
            ]) {
                problems.push(
                    ...(await walk(browser, { ...options, viewport }, async (page, path) => {
                        const main = page.locator('main').first();
                        const visible =
                            (await main.count()) > 0 ? await main.isVisible() : await page.locator('body').isVisible();
                        const sideways = await page.evaluate(
                            () => document.documentElement.scrollWidth > document.documentElement.clientWidth,
                        );
                        const where = `${path} ${viewport.width}x${viewport.height} ${info.project.name}`;
                        return [
                            ...(visible ? [] : [`${where}: main not visible`]),
                            ...(sideways ? [`${where}: page scrolls sideways`] : []),
                        ];
                    })),
                );
            }
            expect(problems).toEqual([]);
        });

        test('DS-THM-03 the dark theme sets the dark colour scheme', async ({ browser, storageState }, info) => {
            const problems = await walk(
                browser,
                contextOptions(info, storageState),
                async (page, path) => {
                    const scheme = await page.evaluate(() => getComputedStyle(document.documentElement).colorScheme);
                    return scheme === 'dark' ? [] : [`${path} ${info.project.name}: color-scheme is ${scheme} in dark`];
                },
                'dark',
            );
            expect(problems).toEqual([]);
        });
    });
}
