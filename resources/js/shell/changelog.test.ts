import { readFileSync, readdirSync } from 'node:fs';
import path from 'node:path';

import { describe, expect, it } from 'vitest';

import { CHANGELOG_SEEN_KEY, germanDate, markSeen, newestOf, unseen } from './changelog';
import { memoryStore } from './storage';

const blocked = {
    getItem: () => {
        throw new Error('blocked');
    },
    setItem: () => {
        throw new Error('blocked');
    },
};

describe('changelog dot', () => {
    it('reads the newest key from the shared props', () => {
        expect(newestOf({ changelogNewest: '26.12.1' })).toBe('26.12.1');
        expect(newestOf({ changelogNewest: '' })).toBeNull();
        expect(newestOf({ changelogNewest: 3 })).toBeNull();
        expect(newestOf({})).toBeNull();
    });

    it('shows until the newest version is marked seen, and again for a newer one', () => {
        const store = memoryStore();
        expect(unseen(store, '26.12.1')).toBe(true);
        markSeen(store, '26.12.1');
        expect(store.getItem(CHANGELOG_SEEN_KEY)).toBe('26.12.1');
        expect(unseen(store, '26.12.1')).toBe(false);
        expect(unseen(store, '26.12.2')).toBe(true);
    });

    it('shows nothing without a newest version and stores nothing', () => {
        const store = memoryStore();
        expect(unseen(store, null)).toBe(false);
        markSeen(store, null);
        expect(store.getItem(CHANGELOG_SEEN_KEY)).toBeNull();
    });

    it('survives blocked storage', () => {
        expect(unseen(blocked, '26.12.1')).toBe(true);
        expect(() => markSeen(blocked, '26.12.1')).not.toThrow();
        expect(unseen(undefined, '26.12.1')).toBe(true);
    });

    it('writes dates the German way', () => {
        expect(germanDate('2026-12-09')).toBe('09.12.2026');
        expect(germanDate('09.12.2026')).toBe('09.12.2026');
        expect(germanDate('2026-12-9')).toBe('2026-12-9');
    });
});

describe('changelog text', () => {
    it('is never rendered as HTML anywhere in the client', () => {
        const files = (dir: string): string[] =>
            readdirSync(dir, { withFileTypes: true }).flatMap((entry) =>
                entry.isDirectory() ? files(path.join(dir, entry.name)) : [path.join(dir, entry.name)],
            );
        const offenders = files('resources/js').filter(
            (file) => /\.tsx?$/.test(file) && readFileSync(file, 'utf8').includes('dangerously' + 'SetInnerHTML'),
        );
        expect(offenders).toEqual([]);
    });
});
