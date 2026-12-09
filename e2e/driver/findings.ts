import { createHash } from 'node:crypto';

import type { ScenarioReport } from './metrics.ts';
import type { RunResult } from './run.ts';

// Findings from scenario runs become issues (issue #193, AIC-07, AC-Q5). The repository is public:
// a finding carries scenario, metric, numbers, IDs and codes only. Text the app showed (messages,
// disabled reasons, page content) never enters a finding; that is what tests/findings.spec.ts checks.

export interface Finding {
    fingerprint: string;
    kind: 'failed-run' | 'budget' | 'accessibility';
    scenario: string;
    title: string;
    /** Facts as key/value pairs of repository vocabulary (IDs, codes, numbers). */
    facts: [string, string][];
}

const ID = /^[a-z][a-z0-9-]*(\.[a-z][a-zA-Z0-9-]*)+(:[A-Za-z0-9._-]+)?(~\d+)?$/;
const fingerprint = (...parts: string[]) => createHash('sha256').update(parts.join('|')).digest('hex').slice(0, 16);

/** The refusal code or the kind of unmet expectation, never the text around it. */
function failureCode(failure: string): string {
    const refused = /^refused: ([a-z_]+)/.exec(failure);
    if (refused) return `refused:${refused[1]}`;
    if (failure.startsWith('page is ')) return 'wrong-page';
    if (failure.startsWith('zone is ')) return 'wrong-zone';
    if (failure.startsWith('not signed in') || failure.startsWith('still signed in')) return 'sign-in-state';
    if (failure.startsWith('action ') && failure.includes('is not on the page')) return 'action-missing';
    if (failure.startsWith('action ')) return 'action-state';
    if (failure.startsWith('no ')) return 'message-missing';
    return 'other';
}

export function findings(reports: ScenarioReport[], results: RunResult[]): Finding[] {
    const out = new Map<string, Finding>();
    for (const result of results.filter((r) => !r.success)) {
        const index = result.steps.length - 1;
        const failed = result.steps[index]!;
        const code = failureCode(failed.failure ?? '');
        const step = failed.step;
        const target =
            'press' in step
                ? step.press
                : 'fill' in step
                  ? step.fill.field
                  : 'navigate' in step
                    ? 'navigate'
                    : 'expect';
        const fp = fingerprint('failed-run', result.scenario, String(index), code);
        if (out.has(fp)) continue;
        out.set(fp, {
            fingerprint: fp,
            kind: 'failed-run',
            scenario: result.scenario,
            title: `UX: scenario ${result.scenario} fails at step ${index + 1} (${code})`,
            facts: [
                ['step', String(index + 1)],
                ['target', ID.test(target) ? target : 'expect'],
                ['code', code],
                ['page before', result.steps[index - 1]?.after.page ?? result.start.page],
                ['page after', failed.after.page],
            ],
        });
    }
    for (const report of reports) {
        for (const breach of report.breaches) {
            const metric = breach.split(' ')[0]!;
            if (metric === 'taskSuccess' || metric === 'axeSeriousOrCritical') continue; // own findings
            const fp = fingerprint('budget', report.scenario, metric);
            out.set(fp, {
                fingerprint: fp,
                kind: 'budget',
                scenario: report.scenario,
                title: `UX: ${metric} over budget in scenario ${report.scenario}`,
                facts: [
                    ['metric', metric],
                    ['measured', String(report[metric as keyof ScenarioReport])],
                    ['budget', breach.slice(breach.indexOf('(budget ') + 8, -1)],
                    ['runs', String(report.runs)],
                ],
            });
        }
        for (const violation of report.axe) {
            // "Page: rule (impact)": page components and axe rule IDs are code, not app text.
            const match = /^([\w/]+): ([a-z0-9-]+) \((serious|critical)\)$/.exec(violation);
            if (!match) continue;
            const [, page, rule, impact] = match;
            const fp = fingerprint('accessibility', page!, rule!);
            if (out.has(fp)) continue;
            out.set(fp, {
                fingerprint: fp,
                kind: 'accessibility',
                scenario: report.scenario,
                title: `A11y: ${rule} (${impact}) on ${page}`,
                facts: [
                    ['page', page!],
                    ['axe rule', rule!],
                    ['impact', impact!],
                    ['first seen in scenario', report.scenario],
                ],
            });
        }
    }
    return [...out.values()].sort((a, b) => a.fingerprint.localeCompare(b.fingerprint));
}

export const MARKER = (fp: string) => `<!-- ai-finding: ${fp} -->`;

export function issueBody(finding: Finding, run: string): string {
    return [
        MARKER(finding.fingerprint),
        '### Bundle',
        '',
        'None (found by the UX scenarios, okf/ai-control/ux-metrics.md); parent: #187',
        '',
        '### Requirement IDs',
        '',
        'AIC-06, AIC-07',
        '',
        '### Finding',
        '',
        '| | |',
        '|---|---|',
        `| kind | ${finding.kind} |`,
        `| scenario | \`e2e/scenarios/${finding.scenario}.json\` |`,
        ...finding.facts.map(([key, value]) => `| ${key} | ${value} |`),
        `| run | ${run} |`,
        '',
        '### Replay',
        '',
        '```sh',
        `VITE_TEST_ENV=1 npm run build && cargo run &`,
        `npm --prefix e2e run scenarios -- ${finding.scenario} --repeat 3`,
        '```',
        '',
        '### Acceptance criteria',
        '',
        '- [ ] The scenario run is green and the report shows no breach for this finding.',
        '- [ ] A deterministic test or check fails on the cause before the fix (okf/ops/standing-rules.md).',
        '',
        'Claude adds the cause and the user story after reading the report; app text is never copied here (AC-Q5).',
        '',
        '---',
        '_Generated by [Claude Code](https://claude.ai/code)_',
    ].join('\n');
}
