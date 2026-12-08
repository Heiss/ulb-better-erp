import { execFileSync } from 'node:child_process';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

const root = resolve(dirname(fileURLToPath(import.meta.url)), '../..');

/** Runs a console command of the application (as `user:create` in account.ts); returns its output or throws. */
export function cli(args: string[]): string {
    const bin = process.env.ULB_BIN ?? join(root, 'target/debug/ulb-better-erp');
    return execFileSync(bin, args, { cwd: root, stdio: 'pipe', encoding: 'utf8' });
}
