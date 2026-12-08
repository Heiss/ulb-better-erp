import { test as setup } from '@playwright/test';

import { cli } from './cli';

// Issue #10: the generic demo organisation (seeder `organisation`, idempotent)
// and one space in a central team and one in an institute. Runs once, before
// the projects that use them.
setup('demo organisation with two team spaces', () => {
    cli(['db:seed', 'organisation', '--force']);
    for (const [space, team] of [
        ['Raum Team 1.1.1', 'Team 1.1.1'],
        ['Raum Team A.1', 'Team A.1'],
    ]) {
        try {
            cli(['space:create', space, '--team', team]);
        } catch (error) {
            // A second local run finds the spaces of the first.
            const { stdout, stderr } = error as { stdout?: string; stderr?: string };
            if (!`${stdout ?? ''}${stderr ?? ''}`.includes('has a space already')) throw error;
        }
    }
});
