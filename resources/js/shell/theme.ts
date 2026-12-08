// Light by default, dark by switch; never follows the system mode (UX-02).
export type Theme = 'light' | 'dark';

export const THEME_KEY = 'ulb.theme';

type Store = Pick<Storage, 'getItem' | 'setItem'>;

export function storedTheme(store: Store | undefined): Theme {
    try {
        return store?.getItem(THEME_KEY) === 'dark' ? 'dark' : 'light';
    } catch {
        return 'light';
    }
}

export function storeTheme(store: Store | undefined, theme: Theme): void {
    try {
        store?.setItem(THEME_KEY, theme);
    } catch {
        // Storage may be blocked; the switch still works for this page.
    }
}

export function applyTheme(root: HTMLElement, theme: Theme): void {
    root.dataset.theme = theme;
    root.classList.toggle('dark', theme === 'dark');
    root.style.colorScheme = theme;
}
