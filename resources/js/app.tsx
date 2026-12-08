import '../css/app.css';
import { createInertiaApp, router } from '@inertiajs/react';

import { applyTheme, storedTheme } from './shell/theme';

// Before the first render, so a dark choice never flashes light (no server-side rendering).
applyTheme(document.documentElement, storedTheme(window.localStorage));

void createInertiaApp({
    serverHead: true,
    progress: {
        color: '#0369a1',
    },
});

if (import.meta.env.DEV && typeof document !== 'undefined') {
    document.addEventListener('laravel:restarted', (event) => {
        event.preventDefault();
        router.reload();
    });
}
