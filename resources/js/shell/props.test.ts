import { describe, expect, it } from 'vitest';

import { userName, zoneOf } from './props';

describe('zoneOf', () => {
    it('is v3 only when the server says so', () => {
        expect(zoneOf({ zone: 'v3' })).toBe('v3');
        expect(zoneOf({ zone: 'V3' })).toBe('v3');
        expect(zoneOf({ zone: 'n' })).toBe('n');
        expect(zoneOf({})).toBe('n');
        expect(zoneOf({ zone: 3 })).toBe('n');
    });
});

describe('userName', () => {
    it('reads auth.user.name', () => {
        expect(userName({ auth: { user: { name: 'Erika' } } })).toBe('Erika');
    });

    it('is nothing without a signed-in user', () => {
        expect(userName({})).toBeNull();
        expect(userName({ auth: { user: null } })).toBeNull();
        expect(userName({ auth: { user: { name: '' } } })).toBeNull();
        expect(userName({ auth: { user: { name: 7 } } })).toBeNull();
    });
});
