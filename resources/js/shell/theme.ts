// Light by default, dark by switch; never follows the system mode (UX-02).
import { readStored, writeStored, type Store } from './storage';

export type Theme = 'light' | 'dark';

export const THEME_KEY = 'ulb.theme';

export function storedTheme(store: Store | undefined): Theme {
    return readStored(store, THEME_KEY) === 'dark' ? 'dark' : 'light';
}

export function storeTheme(store: Store | undefined, theme: Theme): void {
    writeStored(store, THEME_KEY, theme);
}

/** The theme currently applied to the page, the single source the switch shows. */
export function appliedTheme(root: HTMLElement): Theme {
    return root.dataset.theme === 'dark' ? 'dark' : 'light';
}

export function applyTheme(root: HTMLElement, theme: Theme): void {
    root.dataset.theme = theme;
    root.classList.toggle('dark', theme === 'dark');
    root.style.colorScheme = theme;
}
