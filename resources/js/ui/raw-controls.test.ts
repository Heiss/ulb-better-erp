import { readFileSync, readdirSync } from 'node:fs';
import { join, relative } from 'node:path';
import { describe, expect, it } from 'vitest';

/**
 * Every interactive control goes through `resources/js/ui/` so that the AI bridge sees its state
 * (okf/ai-control/ui-bridge.md, AIC-01, AIC-02). This check fails on a raw control elsewhere.
 */
const ROOT = join(__dirname, '..');
const RAW: [RegExp, string][] = [
    [/<(button|input|select|textarea)\b/, 'raw form control'],
    [/<a\s/, 'raw <a>'],
    [/<Link\b/, 'Inertia <Link>'],
    [/\bonClick=/, 'onClick handler'],
    [/role=["'](button|link|switch|checkbox|menuitem|tab)["']/, 'ARIA widget role'],
];

function files(dir: string): string[] {
    return readdirSync(dir, { withFileTypes: true }).flatMap((entry) => {
        const path = join(dir, entry.name);
        if (entry.isDirectory()) return path === join(ROOT, 'ui') ? [] : files(path);
        return path.endsWith('.tsx') ? [path] : [];
    });
}

export function rawControls(source: string): { line: number; what: string }[] {
    return source
        .split('\n')
        .flatMap((text, index) =>
            RAW.filter(([pattern]) => pattern.test(text)).map(([, what]) => ({ line: index + 1, what })),
        );
}

describe('raw controls', () => {
    it('finds each kind of raw control', () => {
        expect(rawControls('<button type="button">').map((hit) => hit.what)).toEqual(['raw form control']);
        expect(rawControls('<a href="/x">')[0]?.what).toBe('raw <a>');
        expect(rawControls('<Link href="/x">')[0]?.what).toBe('Inertia <Link>');
        expect(rawControls('<div onClick={go}>')[0]?.what).toBe('onClick handler');
        expect(rawControls('<div role="button">')[0]?.what).toBe('ARIA widget role');
        expect(rawControls('<ActionButton uiId="a.b" label="x" />')).toEqual([]);
        expect(rawControls('<abbr title="x">')).toEqual([]);
    });

    it('none outside resources/js/ui', () => {
        const hits = files(ROOT).flatMap((path) =>
            rawControls(readFileSync(path, 'utf8')).map(
                (hit) => `resources/js/${relative(ROOT, path)}:${hit.line}: ${hit.what}; use resources/js/ui/`,
            ),
        );
        expect(hits).toEqual([]);
    });
});
