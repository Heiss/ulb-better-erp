import { readdirSync, readFileSync } from 'node:fs';
import { join, relative } from 'node:path';

import { describe, expect, it } from 'vitest';

// Every page shows the band of zone V3 (#122, okf/architecture/zones.md, Z1): a page either
// uses the shell as its layout (the shell renders <ZoneBand />) or renders <ZoneBand /> itself.
// The server side, that every page shares `zone`, is tests/zones.rs and tests/zones_v3.rs.

const pages = join(import.meta.dirname, '../pages');

function files(directory: string): string[] {
    return readdirSync(directory, { withFileTypes: true }).flatMap((entry) =>
        entry.isDirectory()
            ? files(join(directory, entry.name))
            : entry.name.endsWith('.tsx')
              ? [join(directory, entry.name)]
              : [],
    );
}

/** Source without comments, so a band in a comment does not count. */
function code(source: string): string {
    return source.replace(/\/\*[\s\S]*?\*\//g, '').replace(/^\s*\/\/.*$/gm, '');
}

function showsBand(text: string): boolean {
    const source = code(text);
    return /\.layout\s*=\s*\([^)]*\)\s*=>\s*<Shell>/.test(source) || /<ZoneBand\s*\/>/.test(source);
}

describe('zone band', () => {
    it('recognises the two ways a page shows the band', () => {
        expect(showsBand('Home.layout = (page: ReactNode) => <Shell>{page}</Shell>;')).toBe(true);
        expect(showsBand('return (<><ZoneBand /><main /></>);')).toBe(true);
        expect(showsBand('return <main />;')).toBe(false);
        expect(showsBand("import ZoneBand from '../shell/ZoneBand';")).toBe(false);
        expect(showsBand('// <ZoneBand />\nreturn <main />;')).toBe(false);
        expect(showsBand('/* Home.layout = (page) => <Shell>{page}</Shell> */')).toBe(false);
    });

    it('is shown by every page', () => {
        const all = files(pages);
        expect(all.length).toBeGreaterThan(5);
        const without = all
            .filter((file) => !showsBand(readFileSync(file, 'utf8')))
            .map((file) => relative(pages, file));
        expect(without).toEqual([]);
    });

    it('is in the shell', () => {
        expect(readFileSync(join(import.meta.dirname, 'Shell.tsx'), 'utf8')).toMatch(/<ZoneBand\s*\/>/);
    });
});
