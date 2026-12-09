import type { RunResult, Snapshot } from './run.ts';
import type { Scenario, Step } from './scenario.ts';

// UX metrics of scenario runs (issue #192). Formulas and sources: okf/ai-control/ux-metrics.md.
// Pure functions: unit-tested in tests/metrics.spec.ts on fixed input.

/** KLM operator times in seconds (Card, Moran, Newell 1980). */
export const KLM = { K: 0.28, P: 1.1, B: 0.1, H: 0.4, M: 1.35 } as const;

const acts = (steps: Step[]) => steps.filter((step) => !('expect' in step));

/** Predicted time of a skilled person for the scenario's steps, in seconds. */
export function klmSeconds(steps: Step[]): number {
    const click = KLM.M + KLM.P + 2 * KLM.B;
    const seconds = acts(steps).reduce((sum, step) => {
        if ('fill' in step) return sum + click + 2 * KLM.H + KLM.K * step.fill.value.length;
        return sum + click;
    }, 0);
    return Math.round(seconds * 100) / 100;
}

/** Lostness (Smith 1996): S page visits, N distinct pages, R pages the task needs. 0 = straight path. */
export function lostness(pages: string[], needed: number): number {
    const visits = pages.filter((page, index) => index === 0 || page !== pages[index - 1]);
    const S = visits.length;
    const N = new Set(visits).size;
    if (S === 0 || N === 0) return 0;
    const value = Math.sqrt((N / S - 1) ** 2 + (needed / N - 1) ** 2);
    return Math.round(value * 1000) / 1000;
}

/** A state with no enabled, visible action at all and no message: the person cannot go on. */
export function isDeadEnd(state: Snapshot): boolean {
    return state.messages.length === 0 && !state.actions.some((action) => action.enabled && action.visible);
}

export function percentile(values: number[], p: number): number | null {
    if (values.length === 0) return null;
    const sorted = [...values].sort((a, b) => a - b);
    return sorted[Math.min(sorted.length - 1, Math.ceil((p / 100) * sorted.length) - 1)]!;
}

export interface RunMetrics {
    success: boolean;
    efficiency: number | null;
    lostness: number;
    deadEnds: number;
    unexpectedAlerts: number;
    problems: number;
    ms: number;
}

export function runMetrics(scenario: Scenario, run: RunResult): RunMetrics {
    const done = run.steps.filter((step) => !('expect' in step.step)).length;
    const expected = new Set(
        scenario.steps.flatMap((step) => ('expect' in step && step.expect.message ? [step.expect.message.text] : [])),
    );
    const states = [run.start, ...run.steps.map((step) => step.after)];
    const alerts = new Set(
        states.flatMap((state) =>
            state.messages.filter((m) => m.kind === 'alert' && !expected.has(m.text)).map((m) => m.text),
        ),
    );
    return {
        success: run.success,
        efficiency: run.success && done > 0 ? Math.round((scenario.optimalSteps / done) * 1000) / 1000 : null,
        lostness: lostness(
            states.map((state) => state.page),
            scenario.pagesNeeded,
        ),
        deadEnds: states.filter(isDeadEnd).length,
        unexpectedAlerts: alerts.size,
        problems: run.problems.length,
        ms: run.ms,
    };
}

export interface Budgets {
    taskSuccess: number;
    stepEfficiency: number;
    lostness: number;
    deadEnds: number;
    unexpectedAlerts: number;
    problems: number;
    lcpMs: number;
    inpMs: number;
    cls: number;
    axeSeriousOrCritical: number;
    serverP95Ms: number;
    /** Requests that are slow by design, with the reason; left out of the server p95, never of the report. */
    slowOnPurpose: Record<string, string>;
}

/** For each budget, whether a larger value is better (it may only rise) or worse (it may only fall). */
export const HIGHER_IS_BETTER: Record<Exclude<keyof Budgets, 'slowOnPurpose'>, boolean> = {
    taskSuccess: true,
    stepEfficiency: true,
    lostness: false,
    deadEnds: false,
    unexpectedAlerts: false,
    problems: false,
    lcpMs: false,
    inpMs: false,
    cls: false,
    axeSeriousOrCritical: false,
    serverP95Ms: false,
};

export interface ScenarioReport {
    scenario: string;
    runs: number;
    taskSuccess: number;
    stepEfficiency: number | null;
    lostness: number;
    deadEnds: number;
    unexpectedAlerts: number;
    problems: number;
    timeP75Ms: number;
    klmSeconds: number;
    lcpMs: number | null;
    inpMs: number | null;
    cls: number | null;
    axeSeriousOrCritical: number;
    axe: string[];
    serverP95Ms: number | null;
    breaches: string[];
}

const round = (value: number | null, digits = 0) =>
    value === null ? null : Math.round(value * 10 ** digits) / 10 ** digits;

export function scenarioReport(scenario: Scenario, runs: RunResult[], budgets: Budgets): ScenarioReport {
    const metrics = runs.map((run) => runMetrics(scenario, run));
    const efficiencies = metrics.flatMap((m) => (m.efficiency === null ? [] : [m.efficiency]));
    const severe = new Set(
        runs.flatMap((run) =>
            run.axe
                .filter((v) => v.impact === 'serious' || v.impact === 'critical')
                .map((v) => `${v.page}: ${v.id} (${v.impact})`),
        ),
    );
    const vital = (key: 'lcpMs' | 'inpMs' | 'cls') =>
        percentile(
            runs.flatMap((run) => (run.vitals[key] === null ? [] : [run.vitals[key]!])),
            75,
        );
    const report: ScenarioReport = {
        scenario: scenario.name,
        runs: runs.length,
        taskSuccess: round(metrics.filter((m) => m.success).length / Math.max(1, runs.length), 3)!,
        stepEfficiency: efficiencies.length === 0 ? null : Math.min(...efficiencies),
        lostness: Math.max(0, ...metrics.map((m) => m.lostness)),
        deadEnds: Math.max(0, ...metrics.map((m) => m.deadEnds)),
        unexpectedAlerts: Math.max(0, ...metrics.map((m) => m.unexpectedAlerts)),
        problems: Math.max(0, ...metrics.map((m) => m.problems)),
        timeP75Ms: round(
            percentile(
                metrics.map((m) => m.ms),
                75,
            ),
        )!,
        klmSeconds: klmSeconds(scenario.steps),
        lcpMs: round(vital('lcpMs')),
        inpMs: round(vital('inpMs')),
        cls: round(vital('cls'), 3),
        axeSeriousOrCritical: severe.size,
        axe: [...severe].sort(),
        serverP95Ms: round(
            percentile(
                runs.flatMap((run) =>
                    run.server
                        .filter((timing) => !(timing.request in budgets.slowOnPurpose))
                        .map((timing) => timing.ms),
                ),
                95,
            ),
        ),
        breaches: [],
    };
    for (const key of Object.keys(HIGHER_IS_BETTER) as (keyof typeof HIGHER_IS_BETTER)[]) {
        const value =
            key === 'serverP95Ms' || key === 'lcpMs' || key === 'inpMs' || key === 'cls' || key === 'stepEfficiency'
                ? report[key]
                : report[key];
        if (value === null || value === undefined) continue;
        const budget = budgets[key];
        const broken = HIGHER_IS_BETTER[key] ? value < budget : value > budget;
        if (broken) report.breaches.push(`${key} ${value} (budget ${HIGHER_IS_BETTER[key] ? '>=' : '<='} ${budget})`);
    }
    return report;
}

/** Budgets may only become stricter; a looser value needs the owner (okf/ai-control/ux-metrics.md). */
export function loosened(base: Budgets, next: Budgets): string[] {
    const numbers = (Object.keys(HIGHER_IS_BETTER) as (keyof typeof HIGHER_IS_BETTER)[]).flatMap((key) => {
        const worse = HIGHER_IS_BETTER[key] ? next[key] < base[key] : next[key] > base[key];
        return worse ? [`${key}: ${base[key]} -> ${next[key]}`] : [];
    });
    const exempted = Object.keys(next.slowOnPurpose)
        .filter((request) => !(request in base.slowOnPurpose))
        .map((request) => `slowOnPurpose: new exception ${request}`);
    return [...numbers, ...exempted];
}

const cell = (value: number | null, unit = '') => (value === null ? '–' : `${value}${unit}`);

export function markdown(reports: ScenarioReport[], budgets: Budgets): string {
    const lines = [
        '# UX report',
        '',
        'Lab values from scenario runs (okf/ai-control/ux-metrics.md). Satisfaction and learnability need people; no tool measures them.',
        '',
        '| Scenario | Runs | Success | Efficiency | Lostness | Dead ends | Alerts | Problems | Time p75 | KLM | LCP p75 | INP p75 | CLS p75 | axe | Server p95 | Verdict |',
        '|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|',
        ...reports.map(
            (r) =>
                `| ${r.scenario} | ${r.runs} | ${r.taskSuccess * 100} % | ${cell(r.stepEfficiency)} | ${r.lostness} | ${r.deadEnds} | ${r.unexpectedAlerts} | ${r.problems} | ${r.timeP75Ms} ms | ${r.klmSeconds} s | ${cell(r.lcpMs, ' ms')} | ${cell(r.inpMs, ' ms')} | ${cell(r.cls)} | ${r.axeSeriousOrCritical} | ${cell(r.serverP95Ms, ' ms')} | ${r.breaches.length === 0 ? 'ok' : `**${r.breaches.join('; ')}**`} |`,
        ),
        '',
        `Budgets: ${JSON.stringify(budgets)}`,
        '',
    ];
    const axe = reports.flatMap((r) => r.axe.map((a) => `- ${r.scenario}: ${a}`));
    if (axe.length > 0) lines.push('## Serious or critical accessibility violations', '', ...axe, '');
    return lines.join('\n');
}
