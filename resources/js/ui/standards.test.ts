import { readFileSync, readdirSync } from 'node:fs';
import { join, relative } from 'node:path';
import { describe, expect, it } from 'vitest';

import { de } from '../i18n/de';

/**
 * Checks that tie the design system to its standards (okf/design/standards.md, okf/design/wcag.md).
 * Each `it` names the rule ID it enforces.
 */
const ROOT = join(__dirname, '..');
const REPO = join(ROOT, '..', '..');
const DESIGN = join(REPO, 'okf', 'design');

/** WCAG 2.2 level A and AA success criteria (https://www.w3.org/TR/WCAG22/), 4.1.1 removed: 55. */
export const WCAG22: Record<string, 'A' | 'AA'> = {
    '1.1.1': 'A',
    '1.2.1': 'A',
    '1.2.2': 'A',
    '1.2.3': 'A',
    '1.2.4': 'AA',
    '1.2.5': 'AA',
    '1.3.1': 'A',
    '1.3.2': 'A',
    '1.3.3': 'A',
    '1.3.4': 'AA',
    '1.3.5': 'AA',
    '1.4.1': 'A',
    '1.4.2': 'A',
    '1.4.3': 'AA',
    '1.4.4': 'AA',
    '1.4.5': 'AA',
    '1.4.10': 'AA',
    '1.4.11': 'AA',
    '1.4.12': 'AA',
    '1.4.13': 'AA',
    '2.1.1': 'A',
    '2.1.2': 'A',
    '2.1.4': 'A',
    '2.2.1': 'A',
    '2.2.2': 'A',
    '2.3.1': 'A',
    '2.4.1': 'A',
    '2.4.2': 'A',
    '2.4.3': 'A',
    '2.4.4': 'A',
    '2.4.5': 'AA',
    '2.4.6': 'AA',
    '2.4.7': 'AA',
    '2.4.11': 'AA',
    '2.5.1': 'A',
    '2.5.2': 'A',
    '2.5.3': 'A',
    '2.5.4': 'A',
    '2.5.7': 'AA',
    '2.5.8': 'AA',
    '3.1.1': 'A',
    '3.1.2': 'AA',
    '3.2.1': 'A',
    '3.2.2': 'A',
    '3.2.3': 'AA',
    '3.2.4': 'AA',
    '3.2.6': 'A',
    '3.3.1': 'A',
    '3.3.2': 'A',
    '3.3.3': 'AA',
    '3.3.4': 'AA',
    '3.3.7': 'A',
    '3.3.8': 'AA',
    '4.1.2': 'A',
    '4.1.3': 'AA',
};

/** EN 301 549 V4.1.1 clauses beyond clause 9 that the matrix must answer for the web client. */
export const EN301549 = ['5.2', '7.1', '11.8.1', '11.8.2', '11.8.3', '11.8.4', '11.8.5', '12.1.1', '12.2.2'];

interface Row {
    id: string;
    level: string;
    status: string;
    rules: string[];
    note: string;
}

/** Rows of the two matrix tables, split by their section headings. */
export function matrixRows(page: string): { wcag: Row[]; en: Row[] } {
    const wcag: Row[] = [];
    const en: Row[] = [];
    let target: Row[] | null = null;
    for (const line of page.split('\n')) {
        if (line.startsWith('# ')) target = line.includes('WCAG 2.2') ? wcag : line.includes('EN 301 549') ? en : null;
        const cells = line.split('|').map((cell) => cell.trim());
        if (!target || cells.length !== 8 || !/^\d+(\.\d+)+$/.test(cells[1]!)) continue;
        target.push({
            id: cells[1]!,
            level: cells[2]!,
            status: cells[4]!,
            rules: cells[5]!
                .split(',')
                .map((rule) => rule.trim())
                .filter(Boolean),
            note: cells[6]!,
        });
    }
    return { wcag, en };
}

/** Rule ID to its check cell, from every rule table of the design pages. */
export function ruleChecks(pages: string[]): Map<string, string> {
    const checks = new Map<string, string>();
    for (const page of pages) {
        for (const line of page.split('\n')) {
            const cells = line.split('|').map((cell) => cell.trim());
            if (/^DS-[A-Z0-9]+-\d+$/.test(cells[1] ?? '') && cells.length >= 5) checks.set(cells[1]!, cells[3]!);
        }
    }
    return checks;
}

/** DS-A11Y-09: the WCAG criteria the statement must list as gaps: rows neither CI nor n/a, as `c1_3_3` keys. */
export function statementGaps(page: string): string[] {
    return matrixRows(page)
        .wcag.filter((row) => row.status !== 'CI' && row.status !== 'n/a')
        .map((row) => `c${row.id.replaceAll('.', '_')}`);
}

/** DS-STD-01: the matrix is complete and every status is backed by a rule that says the same. */
export function matrixProblems(page: string, checks: Map<string, string>): string[] {
    const { wcag, en } = matrixRows(page);
    const problems: string[] = [];
    const complete = (rows: Row[], expected: string[], what: string) => {
        const seen = rows.map((row) => row.id);
        for (const id of expected) if (!seen.includes(id)) problems.push(`${what} ${id} missing`);
        for (const id of seen) if (!expected.includes(id)) problems.push(`${what} ${id} unknown`);
        for (const id of new Set(seen))
            if (seen.filter((s) => s === id).length > 1) problems.push(`${what} ${id} twice`);
    };
    complete(wcag, Object.keys(WCAG22), 'WCAG');
    complete(en, EN301549, 'EN 301 549');
    for (const row of wcag) {
        if (WCAG22[row.id] && WCAG22[row.id] !== row.level)
            problems.push(`WCAG ${row.id} level ${row.level}, expected ${WCAG22[row.id]}`);
    }
    for (const row of [...wcag, ...en]) {
        for (const rule of row.rules) if (!checks.has(rule)) problems.push(`${row.id} names unknown rule ${rule}`);
        const cells = row.rules.map((rule) => checks.get(rule) ?? '');
        const issue = /^#(\d+)$/.exec(row.status);
        if (row.status === 'CI') {
            if (!cells.some((cell) => /\bCI\b/.test(cell)))
                problems.push(`${row.id} is CI but no named rule is checked in CI`);
        } else if (issue) {
            const pattern = new RegExp(`#${issue[1]}(?!\\d)`);
            if (!cells.some((cell) => pattern.test(cell)))
                problems.push(`${row.id} is #${issue[1]} but no named rule names it`);
        } else if (row.status === '[U]' || row.status === 'n/a') {
            if (row.note.length === 0) problems.push(`${row.id} is ${row.status} without a reason`);
        } else {
            problems.push(`${row.id} has unknown status ${row.status}`);
        }
    }
    return problems;
}

interface Hit {
    line: number;
    rule: string;
    what: string;
}

/** The JSX opening tag around `index`: from the last `<` to the first `/>` or `>` that is not part of `=>`. */
function tagAround(source: string, index: number): string {
    const start = source.lastIndexOf('<', index);
    for (let i = index; i < source.length; i++) {
        if (source[i] === '>' && source[i - 1] !== '=') return source.slice(start, i + 1);
    }
    return source.slice(start);
}

const AUTOCOMPLETE: { field: RegExp; allowed: string[] }[] = [
    { field: /\btype="password"/g, allowed: ['current-password', 'new-password'] },
    { field: /\btype="email"/g, allowed: ['username', 'email'] },
    { field: /\bname="(?:code|otp|totp|one_time_code)"/g, allowed: ['one-time-code'] },
];

/** DS-FRM-06: autofill tokens on credential fields; nothing blocks paste, copy or cut. */
export function credentialHits(source: string): Hit[] {
    const hits: Hit[] = [];
    const lineOf = (index: number) => source.slice(0, index).split('\n').length;
    for (const { field, allowed } of AUTOCOMPLETE) {
        for (const match of source.matchAll(field)) {
            const value = /\bautoComplete="([^"]*)"/.exec(tagAround(source, match.index))?.[1];
            if (!value || !allowed.includes(value)) {
                hits.push({
                    line: lineOf(match.index),
                    rule: 'DS-FRM-06',
                    what: `${match[0]} needs autoComplete ${allowed.join(' or ')}`,
                });
            }
        }
    }
    for (const match of source.matchAll(/\bon(?:Paste|Copy|Cut)\b/g)) {
        hits.push({ line: lineOf(match.index), rule: 'DS-FRM-06', what: `${match[0]} may block password managers` });
    }
    return hits;
}

const OUTLINE_OFF = /^(?:[a-z0-9-]+:)*outline-(?:none|hidden|0)$/;
const FOCUS_OUTLINE = /^(?:[a-z0-9-]+:)*focus-visible:outline(?:-(?!none$|hidden$|0$)[a-z0-9-]+)?$/;

/** DS-A11Y-07: a class list that removes the outline brings a focus-visible outline back. */
export function outlineHits(source: string): Hit[] {
    const hits: Hit[] = [];
    for (const match of source.matchAll(/'([^'\n]*)'|"([^"\n]*)"|`([^`]*)`/g)) {
        const tokens = (match[1] ?? match[2] ?? match[3] ?? '').split(/\s+/);
        if (tokens.some((token) => OUTLINE_OFF.test(token)) && !tokens.some((token) => FOCUS_OUTLINE.test(token))) {
            hits.push({
                line: source.slice(0, match.index).split('\n').length,
                rule: 'DS-A11Y-07',
                what: 'outline removed without a focus-visible:outline partner',
            });
        }
    }
    return hits;
}

/** DS-MOT-02 and DS-THM-03 in the stylesheet. */
export function stylesheetProblems(css: string): string[] {
    const problems: string[] = [];
    const reduced = /@media\s*\(prefers-reduced-motion:\s*reduce\)\s*\{([\s\S]*?)\n\}/.exec(css)?.[1] ?? '';
    for (const property of ['animation-duration', 'transition-duration']) {
        if (!reduced.includes(property)) problems.push(`DS-MOT-02: reduced-motion block does not set ${property}`);
    }
    if (!/html\.dark\s*\{[^}]*color-scheme:\s*dark/.test(css))
        problems.push('DS-THM-03: html.dark does not set color-scheme: dark');
    return problems;
}

function sourceFiles(dir: string): string[] {
    return readdirSync(dir, { withFileTypes: true }).flatMap((entry) => {
        const path = join(dir, entry.name);
        if (entry.isDirectory()) return sourceFiles(path);
        return /\.tsx?$/.test(entry.name) && !/\.test\.tsx?$/.test(entry.name) ? [path] : [];
    });
}

function report(check: (source: string) => Hit[], files: string[]): string[] {
    return files.flatMap((path) =>
        check(readFileSync(path, 'utf8')).map(
            (hit) => `resources/js/${relative(ROOT, path)}:${hit.line}: ${hit.rule} ${hit.what}`,
        ),
    );
}

describe('standards: the checks themselves', () => {
    const checks = new Map([
        ['DS-A', 'CI `x.test.ts`'],
        ['DS-B', '#227'],
        ['DS-C', '[U] review'],
    ]);
    const page = (rows: string) =>
        `# WCAG 2.2\n\n| SC | Level | Criterion | Status | Rules | Note |\n|---|---|---|---|---|---|\n${rows}\n# EN 301 549\n`;
    const all = Object.entries(WCAG22)
        .map(([id, level]) => `| ${id} | ${level} | x | CI | DS-A | |`)
        .join('\n');

    it('DS-STD-01 finds a missing, unknown or doubled criterion', () => {
        const problems = matrixProblems(
            page(all.replace(/\| 2\.5\.8 \|[^\n]*\n?/, '') + '\n| 4.1.1 | A | x | CI | DS-A | |'),
            checks,
        );
        expect(problems).toContain('WCAG 2.5.8 missing');
        expect(problems).toContain('WCAG 4.1.1 unknown');
        expect(problems).toContain('EN 301 549 5.2 missing');
        expect(matrixProblems(page(`${all}\n| 1.1.1 | A | x | CI | DS-A | |`), checks)).toContain('WCAG 1.1.1 twice');
    });

    it('DS-STD-01 finds a wrong level, an unknown rule and a status no rule backs', () => {
        const rows = all
            .replace('| 1.1.1 | A | x | CI | DS-A | |', '| 1.1.1 | AA | x | CI | DS-A | |')
            .replace('| 1.2.1 | A | x | CI | DS-A | |', '| 1.2.1 | A | x | CI | DS-Z | |')
            .replace('| 1.2.2 | A | x | CI | DS-A | |', '| 1.2.2 | A | x | CI | DS-C | |')
            .replace('| 1.2.3 | A | x | CI | DS-A | |', '| 1.2.3 | A | x | #22 | DS-B | |')
            .replace('| 1.2.4 | AA | x | CI | DS-A | |', '| 1.2.4 | AA | x | n/a | | |');
        const problems = matrixProblems(page(rows), checks);
        expect(problems).toContain('WCAG 1.1.1 level AA, expected A');
        expect(problems).toContain('1.2.1 names unknown rule DS-Z');
        expect(problems).toContain('1.2.2 is CI but no named rule is checked in CI');
        expect(problems).toContain('1.2.3 is #22 but no named rule names it');
        expect(problems).toContain('1.2.4 is n/a without a reason');
    });

    it('DS-A11Y-09 takes the open and unchecked WCAG rows as statement gaps', () => {
        const rows = page(
            '| 1.1.1 | A | x | CI | DS-A | |\n| 1.3.3 | A | x | [U] | DS-C | r |\n| 1.2.1 | A | x | n/a | | r |\n| 2.5.8 | AA | x | #22 | DS-B | |',
        );
        expect(statementGaps(rows)).toEqual(['c1_3_3', 'c2_5_8']);
    });

    it('DS-FRM-06 finds credential fields without autofill and paste blocking', () => {
        const rules = (source: string) => credentialHits(source).map((hit) => hit.what);
        expect(rules('<Field name="password" type="password" onChange={(e) => x(e)} />')[0]).toContain(
            'type="password"',
        );
        expect(rules('<Field type="password" autoComplete="current-password" />')).toEqual([]);
        expect(rules('<Field type="email" autoComplete="off" />')[0]).toContain('type="email"');
        expect(rules('<Field name="code" inputMode="numeric" />')[0]).toContain('one-time-code');
        expect(rules('<Field name="code" autoComplete="one-time-code" />')).toEqual([]);
        expect(rules('<Field onPaste={(e) => e.preventDefault()} />')[0]).toContain('onPaste');
    });

    it('DS-A11Y-07 finds a removed outline without a focus partner', () => {
        expect(outlineHits("'focus:outline-none focus:ring-2'")).toHaveLength(1);
        expect(outlineHits("'outline-hidden focus-visible:outline-2 focus-visible:outline-sky-700'")).toEqual([]);
        expect(outlineHits("'outline-none focus-visible:outline-none'")).toHaveLength(1);
    });

    it('DS-MOT-02 and DS-THM-03 find a stylesheet without them', () => {
        expect(stylesheetProblems('html { color-scheme: light; }')).toHaveLength(3);
        expect(
            stylesheetProblems(
                'html.dark {\n color-scheme: dark;\n}\n@media (prefers-reduced-motion: reduce) {\n * { animation-duration: 0s; transition-duration: 0s; }\n}',
            ),
        ).toEqual([]);
    });
});

describe('standards: the repository', () => {
    const pages = readdirSync(DESIGN)
        .filter((name) => name.endsWith('.md'))
        .map((name) => readFileSync(join(DESIGN, name), 'utf8'));
    const files = sourceFiles(ROOT);

    it('DS-STD-01 the WCAG matrix is complete and every status is backed', () => {
        expect(matrixProblems(readFileSync(join(DESIGN, 'wcag.md'), 'utf8'), ruleChecks(pages))).toEqual([]);
    });

    it('DS-A11Y-09 the statement lists exactly the open and unchecked WCAG criteria', () => {
        const matrix = readFileSync(join(DESIGN, 'wcag.md'), 'utf8');
        expect(Object.keys(de.accessibility.gaps).sort()).toEqual(statementGaps(matrix).sort());
        for (const [key, gap] of Object.entries(de.accessibility.gaps)) {
            expect(gap.title.startsWith(`${key.slice(1).replaceAll('_', '.')} `), key).toBe(true);
        }
    });

    it('DS-FRM-06 credential fields allow autofill and paste', () => {
        expect(report(credentialHits, files)).toEqual([]);
    });

    it('DS-A11Y-07 no focus outline is removed', () => {
        expect(report(outlineHits, files)).toEqual([]);
    });

    it('DS-MOT-02, DS-THM-03 the stylesheet honours reduced motion and the dark colour scheme', () => {
        expect(stylesheetProblems(readFileSync(join(REPO, 'resources', 'css', 'app.css'), 'utf8'))).toEqual([]);
    });
});
