import { cli } from './cli';

// Every page route of the application, read from the server's own route list
// (`route:list --json`), so a new page is walked without editing a spec (#226).
// Same rule as `tests/pages/mod.rs` (#122): every GET route, parameters filled
// with `1` (a missing record shows the error page, also a page), plus a path
// no route answers for the fallback. JSON answers and redirects are skipped
// when visited, not here.

export interface Route {
    methods: string[];
    uri: string;
    middleware: string[];
}

/** Routes that answer in HTML but are no page of the application; mirrors `NOT_PAGES` in tests/pages/mod.rs. */
export const NOT_PAGES = ['/_workflow/resume', '/files/spaces/{space_id}/{file_id}'];

/** A path no route answers; the fallback renders the error page. */
export const MISSING = '/no-such-page';

/** The paths to walk: GET routes outside `/api/` and `/mcp`, in registration order. */
export function pagePaths(routes: Route[]): string[] {
    const paths = routes
        .filter((route) => route.methods.includes('GET') || route.methods.includes('ANY'))
        .filter((route) => !NOT_PAGES.includes(route.uri))
        .filter((route) => !route.uri.startsWith('/api/') && route.uri !== '/mcp')
        .map((route) =>
            route.uri.startsWith('/{fallback')
                ? MISSING
                : route.uri
                      .split('/')
                      .map((part) => (part.startsWith('{') ? '1' : part))
                      .join('/'),
        );
    return [...new Set(paths)];
}

/** The page paths of the running build. */
export function serverPagePaths(): string[] {
    return pagePaths(JSON.parse(cli(['route:list', '--json', '--method', 'GET'])) as Route[]);
}
