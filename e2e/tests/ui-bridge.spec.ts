import { account } from './account';
import { expect, test } from './fixtures';
import { fill, press, uiState } from '../driver/bridge';
import { serverPagePaths } from './pages';

// Acceptance criteria of issue #189 (AIC-01..03): the AI reads and drives the web client
// through the bridge only. The DOM is read here only to prove the bridge tells the truth.

test('state lists page, user and every action with its enabled state, without HTML', async ({ page }) => {
    await page.goto('/');
    let state = await uiState(page);
    // On a phone the navigation is mounted only while the menu is open.
    if (state.actions.find((action) => action.id === 'shell.menu')?.visible)
        state = (await press(page, 'shell.menu')).state;
    expect(state.schema).toBe(1);
    expect(state.page.component).toBe('Home');
    expect(state.user).not.toBeNull();
    expect(state.busy).toBe(false);
    const ids = state.actions.map((action) => action.id);
    expect(ids).toEqual(expect.arrayContaining(['shell.nav:assigned', 'shell.nav:home', 'chat.toggle']));
    expect(JSON.stringify(state)).not.toMatch(/<\w+[\s>]/);
    for (const action of state.actions.filter((a) => !a.enabled)) expect(action.reason).toBeTruthy();
});

for (const path of ['/', '/assigned', '/search?q=Antrag', '/login']) {
    test(`registry and DOM agree on every action of ${path}`, async ({ page }) => {
        await page.goto(path);
        const state = await uiState(page);
        expect(state.actions.length).toBeGreaterThan(0);
        for (const action of state.actions) {
            const element = page.locator(`[data-ui-id="${action.id}"]`);
            await expect(element, action.id).toHaveCount(1);
            const disabled = await element.evaluate(
                (el) => (el as HTMLButtonElement).disabled === true || el.getAttribute('aria-disabled') === 'true',
            );
            expect(disabled, action.id).toBe(!action.enabled);
            expect(await element.isVisible(), action.id).toBe(action.visible);
        }
    });
}

test('press and fill drive the client and return the new state', async ({ page }) => {
    await page.goto('/');
    let state = await uiState(page);
    if (state.actions.find((action) => action.id === 'shell.menu')?.visible) {
        state = (await press(page, 'shell.menu')).state;
    }
    const dark = state.actions.find((action) => action.id === 'shell.dark-mode');
    expect(dark?.on).toBe(false);
    const toggled = await press(page, 'shell.dark-mode');
    expect(toggled.ok).toBe(true);
    expect(toggled.state.actions.find((action) => action.id === 'shell.dark-mode')?.on).toBe(true);
    await press(page, 'shell.dark-mode');

    expect((await fill(page, 'shell.search', 'Antrag')).ok).toBe(true);
    const searched = await press(page, 'shell.search-submit');
    expect(searched.ok).toBe(true);
    expect(searched.state.page.component).toBe('Search');
    expect(searched.state.page.url).toBe('/search?q=Antrag');
});

test('an unknown action is refused and changes nothing', async ({ page }) => {
    await page.goto('/');
    const outcome = await press(page, 'shell.does-not-exist');
    expect(outcome).toMatchObject({ ok: false, refused: 'unknown' });
    expect(outcome.state.page.component).toBe('Home');
});

test.describe('as a guest', () => {
    test.use({ storageState: { cookies: [], origins: [] } });

    test('signs in through the bridge; a wrong password shows the alert in the state', async ({ page }) => {
        await page.goto('/login');
        const { email, password } = account();
        await fill(page, 'login.email', email);
        await fill(page, 'login.password', 'not the password');
        const wrong = await press(page, 'login.submit');
        expect(wrong.state.page.component).toBe('auth/Login');
        expect(wrong.state.messages).toContainEqual({
            kind: 'alert',
            text: 'Anmeldung fehlgeschlagen. Bitte E-Mail-Adresse und Passwort prüfen.',
        });
        expect(wrong.state.fields.find((field) => field.id === 'login.password')?.value).not.toBe('not the password');

        await fill(page, 'login.email', email);
        await fill(page, 'login.password', password);
        const signedIn = await press(page, 'login.submit');
        expect(signedIn.ok).toBe(true);
        expect(signedIn.state.page.component).not.toBe('auth/Login');
        expect(signedIn.state.user).not.toBeNull();
    });
});

// Generic (#49: the bridge could not fill a textarea): every field the bridge lists on any page can
// be filled through it, whatever element renders it. A new control kind fails here, not in a session.
test('the bridge fills every field on every page', async ({ page }, testInfo) => {
    // One project is enough: the field kinds do not depend on the viewport, and a second walk only adds
    // load next to the scenario runs, whose bridge wait has a 5 s limit.
    test.skip(testInfo.project.name !== 'desktop', 'walked once, on desktop');
    test.setTimeout(120_000);
    const skip = new Set(['hidden', 'file', 'checkbox', 'radio']);
    for (const path of serverPagePaths()) {
        const response = await page.goto(path);
        if (response === null || !(response.headers()['content-type'] ?? '').includes('text/html')) continue;
        const fields = (await uiState(page)).fields.filter((field) => field.visible && !skip.has(field.type));
        for (const field of fields) {
            const outcome = await fill(page, field.id, 'Brücke');
            expect(outcome.ok, `${path} ${field.id}`).toBe(true);
        }
    }
});
