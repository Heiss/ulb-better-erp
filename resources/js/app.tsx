import '../css/app.css';
import { createInertiaApp, router } from '@inertiajs/react';

import { configureLive } from './shell/live';
import { applyTheme, storedTheme } from './shell/theme';
import { installBridge } from './ui/bridge';
import { uiRegistry } from './ui/registry';

// Before the first render, so a dark choice never flashes light (no server-side rendering).
applyTheme(document.documentElement, storedTheme(window.localStorage));

// Test environments only (okf/ai-control/ui-bridge.md): the release build drops this branch and
// the bridge with it; CI checks the release bundle for `__ulbUi`. Before the app, so the first
// page's navigate event is seen.
if (import.meta.env.VITE_TEST_ENV === '1') installBridge(window, router, uiRegistry);

configureLive();

void createInertiaApp({
    serverHead: true,
    // The bar's rules are in app.css: an injected <style> breaks the strict CSP (#272).
    progress: {
        includeCSS: false,
    },
});

if (import.meta.env.DEV && typeof document !== 'undefined') {
    document.addEventListener('laravel:restarted', (event) => {
        event.preventDefault();
        router.reload();
    });
}
