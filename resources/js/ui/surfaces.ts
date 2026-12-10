/**
 * The surfaces of the web client (DS-SUR-01, okf/design/tokens.md): a grey canvas, white panels at
 * its edges (navigation, chat, phone header) and a white sheet that carries the content of a page.
 * `resources/css/app.css` gives `body` the canvas colours; `surfaces.test.ts` keeps both in step.
 */
export const canvas = 'bg-zinc-100 dark:bg-zinc-950';
export const panel = 'bg-white dark:bg-zinc-900';
export const sheet = 'rounded-lg border border-zinc-200 bg-white p-5 dark:border-zinc-700 dark:bg-zinc-900';
