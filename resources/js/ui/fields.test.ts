import { describe, expect, it } from 'vitest';

import { clearSent } from './fields';

describe('clearSent', () => {
    it('empties the field that still holds the sent text', () => {
        expect(clearSent('Hallo')('Hallo')).toBe('');
    });

    it('keeps text typed while the request ran', () => {
        expect(clearSent('Hallo')('Notiz')).toBe('Notiz');
        expect(clearSent('Hallo')('Hallo und mehr')).toBe('Hallo und mehr');
    });
});
