import type { Page } from '@playwright/test';

// Calls of the test-env UI bridge (resources/js/ui/bridge.ts, okf/ai-control/ui-bridge.md).
// Only these fixed functions: no selectors, no HTML.

export interface UiAction {
    id: string;
    label: string;
    kind: string;
    enabled: boolean;
    reason?: string;
    on?: boolean;
    href?: string;
    visible: boolean;
}

export interface UiState {
    schema: number;
    page: { component: string; url: string; title: string };
    user: string | null;
    zone: string | null;
    busy: boolean;
    actions: UiAction[];
    fields: { id: string; label: string; type: string; value: string; error: string | null; visible: boolean }[];
    messages: { kind: 'status' | 'alert'; text: string }[];
    dialogs: { title: string }[];
}

export type Outcome = { ok: boolean; refused?: string; reason?: string; state: UiState };

interface Api {
    state(): UiState;
    press(id: string): Promise<Outcome>;
    fill(id: string, value: string): Promise<Outcome>;
    waitIdle(): Promise<boolean>;
    target(kind: 'action' | 'field', id: string): Target;
}

export type Target =
    | { ok: true; x: number; y: number }
    | { ok: false; refused: string; reason?: string; state: UiState };

// Each function runs in the page, so it names the bridge itself (no closure over this module).
type Win = { __ulbUi: Api };

export async function uiState(page: Page): Promise<UiState> {
    await page.waitForFunction(() => (window as unknown as Partial<Win>).__ulbUi !== undefined);
    await page.evaluate(() => (window as unknown as Win).__ulbUi.waitIdle());
    return page.evaluate(() => (window as unknown as Win).__ulbUi.state());
}

export async function press(page: Page, id: string): Promise<Outcome> {
    await uiState(page);
    return page.evaluate((id) => (window as unknown as Win).__ulbUi.press(id), id);
}

export async function fill(page: Page, id: string, value: string): Promise<Outcome> {
    await uiState(page);
    return page.evaluate(([id, value]) => (window as unknown as Win).__ulbUi.fill(id, value), [id, value] as const);
}

/**
 * A trusted press: the bridge checks the action and gives the point, Playwright's mouse clicks it.
 * Trusted input is what Event Timing (INP) measures, and a covering element takes the click.
 */
export async function pressTrusted(page: Page, id: string): Promise<Outcome> {
    await uiState(page);
    const target = await page.evaluate((id) => (window as unknown as Win).__ulbUi.target('action', id), id);
    if (!target.ok) return target;
    await page.mouse.click(target.x, target.y);
    return { ok: true, state: await uiState(page) };
}

/** A trusted fill: click into the field, replace its text by typing input (not a script assignment). */
export async function fillTrusted(page: Page, id: string, value: string): Promise<Outcome> {
    await uiState(page);
    const target = await page.evaluate((id) => (window as unknown as Win).__ulbUi.target('field', id), id);
    if (!target.ok) return target;
    await page.mouse.click(target.x, target.y);
    await page.keyboard.press('ControlOrMeta+A');
    if (value === '') await page.keyboard.press('Delete');
    else await page.keyboard.insertText(value);
    return { ok: true, state: await uiState(page) };
}
