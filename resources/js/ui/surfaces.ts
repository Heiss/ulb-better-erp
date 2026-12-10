/**
 * The surfaces of the web client (DS-SUR-01, okf/design/tokens.md): a grey canvas, white panels at
 * its edges (navigation, chat, phone header) and a white sheet that carries the content of a page.
 * `resources/css/app.css` gives `body` the canvas colours; `surfaces.test.ts` keeps both in step.
 */
export const canvas = 'bg-zinc-100 dark:bg-zinc-950';
export const panel = 'bg-white dark:bg-zinc-900';
export const sheet = 'rounded-lg border border-zinc-200 bg-white p-4 dark:border-zinc-700 dark:bg-zinc-900';

/**
 * The one primary action of a form, dialog or page (DS-CMP-05): filled with the ink colour, as in the
 * owner's design study. Padding and width stay with the caller. No page writes a filled action itself.
 */
export const primaryAction =
    'rounded-md bg-zinc-900 font-semibold text-white hover:bg-zinc-700 disabled:opacity-60 dark:bg-zinc-100 dark:text-zinc-900 dark:hover:bg-zinc-300';
