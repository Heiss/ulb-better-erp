import { describe, expect, it } from 'vitest';

import { memoryStore } from './storage';

import { THEME_KEY, storeTheme, storedTheme } from './theme';

const blocked = {
    getItem: () => {
        throw new Error('blocked');
    },
    setItem: () => {
        throw new Error('blocked');
    },
};

describe('theme', () => {
    it('is light without a stored choice', () => {
        expect(storedTheme(memoryStore())).toBe('light');
        expect(storedTheme(undefined)).toBe('light');
    });

    it('is light for an unknown stored value', () => {
        expect(storedTheme(memoryStore({ [THEME_KEY]: 'system' }))).toBe('light');
    });

    it('remembers dark', () => {
        const store = memoryStore();
        storeTheme(store, 'dark');
        expect(storedTheme(store)).toBe('dark');
        storeTheme(store, 'light');
        expect(storedTheme(store)).toBe('light');
    });

    it('falls back to light when storage is blocked', () => {
        expect(storedTheme(blocked)).toBe('light');
        expect(() => storeTheme(blocked, 'dark')).not.toThrow();
    });
});
