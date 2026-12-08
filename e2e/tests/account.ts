import { execFileSync } from 'node:child_process';
import { randomBytes } from 'node:crypto';
import { mkdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

// The e2e account (issue #8): the setup project creates a staff account with
// a random address and password through the application's `user:create`
// command, so CI needs no step and no password is written in the code.
export interface Account {
    email: string;
    password: string;
}

const here = dirname(fileURLToPath(import.meta.url));
const root = resolve(here, '../..');
const auth = resolve(here, '../.auth');
const file = join(auth, 'account.json');

export function createAccount(): Account {
    const account = {
        email: `e2e-${randomBytes(6).toString('hex')}@example.test`,
        password: randomBytes(18).toString('hex'),
    };
    mkdirSync(auth, { recursive: true });
    const passwordFile = join(auth, 'password');
    writeFileSync(passwordFile, account.password, { mode: 0o600 });
    try {
        const bin = process.env.ULB_BIN ?? join(root, 'target/debug/ulb-better-erp');
        execFileSync(bin, ['user:create', account.email, 'E2E', '--kind', 'staff', '--password-file', passwordFile], {
            cwd: root,
            stdio: 'pipe',
        });
    } finally {
        rmSync(passwordFile, { force: true });
    }
    writeFileSync(file, JSON.stringify(account), { mode: 0o600 });
    return account;
}

export function account(): Account {
    return JSON.parse(readFileSync(file, 'utf8')) as Account;
}
