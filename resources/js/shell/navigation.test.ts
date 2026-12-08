import { describe, expect, it } from 'vitest';

import { navigation } from './navigation';

describe('navigation', () => {
    it('has "Mir zugewiesen" as first entry (UX-03)', () => {
        expect(navigation[0]).toEqual({ href: '/assigned', label: 'shell.assigned' });
    });

    it('has no duplicate targets', () => {
        const hrefs = navigation.map((entry) => entry.href);
        expect(new Set(hrefs).size).toBe(hrefs.length);
    });
});
