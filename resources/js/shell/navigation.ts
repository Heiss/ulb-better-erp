import type { TextKey } from '../i18n';

export interface NavigationEntry {
    href: string;
    label: TextKey;
}

// The search field sits above these entries and "Mir zugewiesen" comes first (UX-03).
// How bundles add entries is open [U] (okf/architecture/shell.md).
export const navigation: readonly NavigationEntry[] = [
    { href: '/assigned', label: 'shell.assigned' },
    { href: '/', label: 'shell.home' },
];
