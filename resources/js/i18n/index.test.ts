import { describe, expect, it } from 'vitest';

import { de } from './de';
import { t } from './index';

function leaves(node: object): string[] {
    return Object.values(node).flatMap((value) => (typeof value === 'string' ? [value] : leaves(value as object)));
}

describe('t', () => {
    it('returns the German text of a key', () => {
        expect(t('shell.assigned')).toBe('Mir zugewiesen');
    });

    it('fills placeholders', () => {
        expect(t('search.noHits', { query: 'Antrag' })).toBe('Keine Treffer für „Antrag“.');
    });

    it('keeps an unknown placeholder visible instead of dropping it', () => {
        expect(t('search.noHits')).toBe('Keine Treffer für „{query}“.');
    });
});

describe('German text table', () => {
    it('has no empty text', () => {
        expect(leaves(de).filter((text) => text.trim() === '')).toEqual([]);
    });

    it('has no technical jargon for stakeholders (UX-04)', () => {
        const jargon = /\b(null|undefined|error|id|url|api|json|http|token|session|dashboard|toggle)\b/i;
        expect(leaves(de).filter((text) => jargon.test(text))).toEqual([]);
    });
});
