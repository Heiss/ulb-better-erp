import { readFileSync, writeFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { parseArgs } from 'node:util';

import { Driver } from './actors.ts';
import { SCENARIOS, loadScenarios, runAll, runnable, writeResults } from './run.ts';
import { type Budgets, loosened, markdown, scenarioReport } from './metrics.ts';
import { fromJournal } from './scenario.ts';

// `npm --prefix e2e run scenarios -- [--parallel N] [--repeat K] [filter]`
// `npm --prefix e2e run scenarios -- --from-journal runs/<run>/journal.jsonl --name <name> --goal "<goal>"`

const { values, positionals } = parseArgs({
    allowPositionals: true,
    options: {
        parallel: { type: 'string', default: '1' },
        repeat: { type: 'string', default: '1' },
        'from-journal': { type: 'string' },
        name: { type: 'string' },
        goal: { type: 'string' },
        budgets: { type: 'string', default: new URL('../ux-budgets.json', import.meta.url).pathname },
        'check-budgets': { type: 'string' },
    },
});

const budgets = JSON.parse(readFileSync(values.budgets, 'utf8')) as Budgets;

if (values['check-budgets'] !== undefined) {
    // CI: budgets only tighten; the base file is main's version.
    const worse = loosened(JSON.parse(readFileSync(values['check-budgets'], 'utf8')) as Budgets, budgets);
    for (const line of worse) console.log(`::error::ux-budgets.json loosened ${line}; loosening needs the owner`);
    process.exitCode = worse.length === 0 ? 0 : 1;
} else if (values['from-journal'] !== undefined) {
    if (values.name === undefined || values.goal === undefined)
        throw new Error('--from-journal needs --name and --goal');
    const scenario = fromJournal(readFileSync(values['from-journal'], 'utf8'), values.name, values.goal);
    const file = join(SCENARIOS, `${scenario.name}.json`);
    writeFileSync(file, `${JSON.stringify(scenario, null, 4)}\n`);
    console.log(`wrote ${file}`);
} else {
    const scenarios = runnable(loadScenarios(positionals[0] ?? ''));
    const runId = `scenarios-${new Date().toISOString().replace(/[:.]/g, '-')}`;
    const driver = new Driver(undefined, runId);
    try {
        const results = await runAll(driver, scenarios, Number(values.parallel), Number(values.repeat));
        const dir = dirname(driver.journal);
        const file = writeResults(dir, results);
        const failed = results.filter((result) => !result.success);
        const reports = scenarios.map((scenario) =>
            scenarioReport(
                scenario,
                results.filter((result) => result.scenario === scenario.name),
                budgets,
            ),
        );
        writeFileSync(join(dir, 'report.json'), `${JSON.stringify(reports, null, 2)}\n`);
        writeFileSync(join(dir, 'report.md'), markdown(reports, budgets));
        const breaches = reports.flatMap((report) => report.breaches.map((breach) => `${report.scenario}: ${breach}`));
        for (const breach of breaches) console.log(`budget broken: ${breach}`);
        for (const result of results) {
            const last = result.steps.at(-1);
            console.log(
                `${result.success ? 'ok  ' : 'FAIL'} ${result.scenario} #${result.run} ${Math.round(result.ms)} ms${last?.failure ? `: ${last.failure}` : ''}`,
            );
        }
        console.log(
            `${results.length - failed.length}/${results.length} runs succeeded; ${file}; ${join(dir, 'report.md')}`,
        );
        process.exitCode = failed.length === 0 && breaches.length === 0 ? 0 : 1;
    } finally {
        await driver.shutdown();
    }
}
