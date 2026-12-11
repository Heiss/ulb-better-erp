import { describe, expect, it } from 'vitest';

import { icons } from '../ui/Icon';
import { navigation } from './navigation';

describe('navigation', () => {
    it('has "Mir zugewiesen" as first entry (UX-03)', () => {
        expect(navigation[0]).toMatchObject({ href: '/assigned', label: 'shell.assigned' });
    });

    it('gives every entry an icon that exists (DS-NAV-02)', () => {
        for (const entry of navigation) expect(Object.keys(icons)).toContain(entry.icon);
    });

    it('has no duplicate targets', () => {
        const hrefs = navigation.map((entry) => entry.href);
        expect(new Set(hrefs).size).toBe(hrefs.length);
    });
});
