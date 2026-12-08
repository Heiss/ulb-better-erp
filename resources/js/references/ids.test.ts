import { readFileSync } from 'node:fs';

import { describe, expect, it } from 'vitest';

import { findIds, isId, segments } from './ids';

interface Cases {
    cases: { text: string; ids: string[] }[];
}

const shared = JSON.parse(
    readFileSync(new URL('../../../crates/core/src/reference_cases.json', import.meta.url), 'utf8'),
) as Cases;

describe('artifact IDs in text', () => {
    it('reads the cases shared with the server', () => {
        expect(shared.cases.length).toBeGreaterThanOrEqual(15);
    });

    for (const { text, ids } of shared.cases) {
        it(`finds ${JSON.stringify(ids)} in ${JSON.stringify(text)}`, () => {
            expect(segments(text).flatMap((segment) => (segment.id === undefined ? [] : [segment.id]))).toEqual(ids);
        });
    }

    it('keeps every character of the text', () => {
        for (const { text } of shared.cases) {
            expect(
                segments(text)
                    .map((segment) => segment.text)
                    .join(''),
            ).toBe(text);
        }
    });

    it('splits plain text and IDs', () => {
        expect(segments('Siehe WI-4 und ORG-12.')).toEqual([
            { text: 'Siehe ' },
            { text: 'WI-4', id: 'WI-4' },
            { text: ' und ' },
            { text: 'ORG-12', id: 'ORG-12' },
            { text: '.' },
        ]);
        expect(segments('')).toEqual([]);
        expect(segments('WI-4')).toEqual([{ text: 'WI-4', id: 'WI-4' }]);
    });

    it('lists each ID once, in order of first appearance', () => {
        expect(findIds('WI-2 ORG-1 WI-2 WI-1')).toEqual(['WI-2', 'ORG-1', 'WI-1']);
    });

    it('checks a single word', () => {
        expect(isId('WI-405')).toBe(true);
        expect(isId(' WI-405')).toBe(false);
        expect(isId('WI-405 ')).toBe(false);
    });
});
