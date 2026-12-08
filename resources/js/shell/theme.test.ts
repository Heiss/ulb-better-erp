import { describe, expect, it } from 'vitest';

import { THEME_KEY, storeTheme, storedTheme } from './theme';

function memory(initial: Record<string, string> = {}) {
    const data = new Map(Object.entries(initial));
    return { getItem: (k: string) => data.get(k) ?? null, setItem: (k: string, v: string) => void data.set(k, v) };
}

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
        expect(storedTheme(memory())).toBe('light');
        expect(storedTheme(undefined)).toBe('light');
    });

    it('is light for an unknown stored value', () => {
        expect(storedTheme(memory({ [THEME_KEY]: 'system' }))).toBe('light');
    });

    it('remembers dark', () => {
        const store = memory();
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
