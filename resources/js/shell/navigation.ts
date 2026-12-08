import type { TextKey } from '../i18n';

export interface NavigationEntry {
    href: string;
    label: TextKey;
}

// Search sits above these entries; "Mir zugewiesen" comes first (UX-03). Bundles add their entries here.
export const navigation: readonly NavigationEntry[] = [
    { href: '/assigned', label: 'shell.assigned' },
    { href: '/', label: 'shell.home' },
];
