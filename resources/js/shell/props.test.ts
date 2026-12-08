import { describe, expect, it } from 'vitest';

import { appName, zoneOf } from './props';

describe('zoneOf', () => {
    it('is v3 only when the server says so', () => {
        expect(zoneOf({ zone: 'v3' })).toBe('v3');
        expect(zoneOf({ zone: 'n' })).toBe('n');
        expect(zoneOf({})).toBe('n');
        expect(zoneOf({ zone: 'V3' })).toBe('v3');
        expect(zoneOf({ zone: 3 })).toBe('n');
    });
});

describe('appName', () => {
    it('is the name only when it is text', () => {
        expect(appName({ name: 'Plattform' })).toBe('Plattform');
        expect(appName({})).toBe('');
        expect(appName({ name: { x: 1 } })).toBe('');
    });
});
