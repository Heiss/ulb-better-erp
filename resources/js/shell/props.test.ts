import { describe, expect, it } from 'vitest';

import { spacesOf, userName, zoneOf } from './props';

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

describe('spacesOf', () => {
    it('turns the shared prop into navigation entries in the given order', () => {
        expect(
            spacesOf({
                spaces: [
                    { id: 2, name: 'alpha', class: 'V1' },
                    { id: 1, name: 'Zeta', class: 'V2' },
                ],
            }),
        ).toEqual([
            { id: 2, name: 'alpha', href: '/spaces/2' },
            { id: 1, name: 'Zeta', href: '/spaces/1' },
        ]);
    });

    it('drops malformed entries and missing props', () => {
        expect(spacesOf({})).toEqual([]);
        expect(spacesOf({ spaces: 'x' })).toEqual([]);
        expect(
            spacesOf({ spaces: [null, { id: '1', name: 'a' }, { id: 1.5, name: 'b' }, { id: 3, name: '' }] }),
        ).toEqual([]);
    });
});
