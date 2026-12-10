import { describe, expect, it } from 'vitest';

import { echoOptions, liveKeyOf } from './liveConfig';

describe('liveKeyOf', () => {
    it('reads the key the server shares', () => {
        expect(liveKeyOf({ live: { key: 'a1b2c3' } })).toBe('a1b2c3');
    });

    it('is nothing without a live server or with a malformed key', () => {
        expect(liveKeyOf({})).toBeNull();
        expect(liveKeyOf({ live: null })).toBeNull();
        expect(liveKeyOf({ live: { key: '' } })).toBeNull();
        expect(liveKeyOf({ live: { key: 7 } })).toBeNull();
        expect(liveKeyOf({ live: { key: 'a b' } })).toBeNull();
        expect(liveKeyOf({ live: { key: 'x'.repeat(201) } })).toBeNull();
    });
});

describe('echoOptions', () => {
    it('connects to the page origin over wss behind https', () => {
        const options = echoOptions('k', { protocol: 'https:', hostname: 'erp.example.test', port: '' });
        expect(options).toMatchObject({
            key: 'k',
            wsHost: 'erp.example.test',
            wsPort: 443,
            wssPort: 443,
            forceTLS: true,
            enabledTransports: ['wss'],
        });
    });

    it('connects over ws to the page port without TLS', () => {
        const options = echoOptions('k', { protocol: 'http:', hostname: 'localhost', port: '8000' });
        expect(options).toMatchObject({
            wsHost: 'localhost',
            wsPort: 8000,
            forceTLS: false,
            enabledTransports: ['ws'],
        });
        expect(echoOptions('k', { protocol: 'http:', hostname: 'h', port: '' }).wsPort).toBe(80);
    });
});
