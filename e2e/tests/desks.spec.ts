import { readFileSync, readdirSync } from 'node:fs';
import { basename, dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';

import { expect, test } from './fixtures';

// A desk is a singleton of its space, and spec files run in parallel: two specs that gave one desk two
// names made each other's save message disappear (tests/desks.ts). Every spec that writes a desk, through
// the page or over REST, takes its name from deskName().

const here = dirname(fileURLToPath(import.meta.url));
const writesDesk = /tickets\/desk|Anlaufstelle speichern/;
const importsDesks = /from\s+['"]\.\/desks['"]/;

test('every spec that writes a ticket desk names it with deskName()', () => {
    const specs = readdirSync(here).filter(
        (file) => file.endsWith('.spec.ts') && file !== basename(fileURLToPath(import.meta.url)),
    );
    const writers = specs.filter((file) => writesDesk.test(readFileSync(join(here, file), 'utf8')));
    expect(writers.length).toBeGreaterThan(1);
    const offenders = writers.filter((file) => {
        const text = readFileSync(join(here, file), 'utf8');
        return !importsDesks.test(text) || !text.includes('deskName(');
    });
    expect(offenders).toEqual([]);
});
