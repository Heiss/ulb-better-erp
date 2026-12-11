import AxeBuilder from '@axe-core/playwright';
import { type Page } from '@playwright/test';

import { newAccount, signIn } from './accounts';
import { cli } from './cli';
import { expect, test } from './fixtures';

// Acceptance criteria of issue #38 a user can see: a workflow is created and edited in the UI, a change
// is a new version, an artifact type is bound to it, and a document's transition runs from its page.
// Rights, REST/MCP parity, versions and the server's checks are tested in tests/workflow_engine.rs.

/** An administrator (role "Administration", every key, so also workflows.manage). */
async function administrator(browser: import('@playwright/test').Browser, baseURL: string | undefined) {
    const account = newAccount('Workflows');
    cli(['db:seed', 'organisation', '--force']);
    cli(['roles:bootstrap', account.email]);
    return signIn(browser, baseURL, account);
}

/** A unique key and name for this run: a second run against the same database finds the first's. */
function unique(): { key: string; name: string } {
    const suffix = `${test
        .info()
        .project.name.replace(/[^a-z0-9]/gi, '')
        .toLowerCase()}${Date.now().toString(36)}`;
    return { key: `e2e_${suffix}`, name: `Ablauf ${suffix}` };
}

async function createWorkflow(page: Page, name: string, key: string) {
    await page.goto('/workflows');
    await expect(page.getByRole('heading', { level: 1 })).toHaveText('Workflows');
    await page.getByLabel('Schlüssel (a-z, 0-9, _ und .)').fill(key);
    await page.getByLabel('Name', { exact: true }).fill(name);
    await page.getByRole('button', { name: 'Anlegen' }).click();
    await expect(page.getByRole('heading', { level: 1 })).toHaveText(name);
}

test('an administrator creates a workflow, saves a change as a new version and binds a type', async ({
    browser,
    baseURL,
}) => {
    const page = await administrator(browser, baseURL);
    const { key, name } = unique();
    await createWorkflow(page, name, key);
    expect((await new AxeBuilder({ page }).analyze()).violations).toEqual([]);
    const states = page.getByRole('list', { name: 'Zustände' });
    await expect(states.getByRole('listitem')).toHaveText([/Offen/, /Erledigt/]);

    const editor = page.getByLabel('Definition in Textform');
    const text = await editor.inputValue();
    await editor.fill(text.replace('"label": "Erledigt"', '"label": "Abgeschlossen"'));
    await page.getByRole('button', { name: 'Als neue Version speichern' }).click();
    await expect(page.getByRole('link', { name: 'Version 2 ansehen' })).toHaveAttribute('aria-current', 'true');
    await expect(states.getByRole('listitem')).toHaveText([/Offen/, /Abgeschlossen/]);
    // The first version is unchanged.
    await page.getByRole('link', { name: 'Version 1 ansehen' }).click();
    await expect(page.getByText('Sie sehen Version 1; die neueste ist 2.')).toBeVisible();
    await expect(states.getByRole('listitem')).toHaveText([/Offen/, /Erledigt/]);

    // A broken text is refused with the server's reasons, and nothing is stored.
    await editor.fill('{ "states": [], "initial": "x", "transitions": [] }');
    await page.getByRole('button', { name: 'Als neue Version speichern' }).click();
    await expect(page.getByRole('alert')).toContainText('at least one state');

    // The answer of the click, not the page after it: the other project's test binds at the same time.
    const id = Number(/\/workflows\/(\d+)/.exec(page.url())?.[1] ?? 0);
    const bindings = await bind(page, ownType(), name);
    expect(bindings).toContainEqual(expect.objectContaining({ artifact_type: ownType(), workflow_id: id }));
    expect((await new AxeBuilder({ page }).analyze()).violations).toEqual([]);
});

/**
 * Binds artifact type `type` to workflow `name` on the list page. Specs of both projects run at once and
 * bind too, so a binding may change right after this one: callers check the answer, not the page after it.
 */
async function bind(page: Page, type: string, name: string): Promise<unknown> {
    await page.goto('/workflows');
    const bindings = page.getByRole('list', { name: 'Welcher Artefakttyp läuft auf welchem Workflow' });
    const row = bindings.getByRole('listitem').filter({ hasText: `(${type})` });
    const answered = page.waitForResponse((response) => response.url().endsWith('/api/workflow-bindings'));
    await row.getByRole('button', { name: `${name} für ${type}` }).click();
    const response = await answered;
    expect(response.status()).toBe(200);
    return response.json();
}

/** A type each project binds alone: tickets on the desktop, work items on the phone. */
function ownType(): string {
    return test.info().project.name === 'phone' ? 'WI' : 'TK';
}

test('a document shows its state, runs a transition and keeps its history', async ({ browser, baseURL }) => {
    const page = await administrator(browser, baseURL);
    const { key, name } = unique();
    await createWorkflow(page, name, key);
    // Organisation units (`ORG`) exist in every build and the administrator sees them all.
    await bind(page, 'ORG', name);
    const units = (await (await page.request.get('/api/org/units')).json()) as { id: number }[];
    // A unit moved by an earlier run stays on its workflow's version; every workflow made on the page
    // starts from the same two states, so either transition button leads on.
    // Each project moves its own unit: both run at once.
    const ids = units.map((entry) => entry.id).sort((a, b) => b - a);
    const unit = ids[test.info().project.name === 'phone' ? 1 : 0];
    await page.goto(`/workflows/documents/ORG-${unit}`);
    await expect(page.getByRole('heading', { level: 1 })).toHaveText(`Status von ORG-${unit}`);
    const current = page.getByRole('list', { name: 'Zustände' }).locator('[aria-current="step"]');
    const before = (await current.textContent()) ?? '';
    await page
        .getByRole('button', { name: /^(Erledigen|Wieder öffnen)$/ })
        .first()
        .click();
    await expect(current).not.toHaveText(before);
    await expect(page.getByRole('list', { name: 'Verlauf' }).getByRole('listitem').first()).toContainText(before);
    expect((await new AxeBuilder({ page }).analyze()).violations).toEqual([]);
});
