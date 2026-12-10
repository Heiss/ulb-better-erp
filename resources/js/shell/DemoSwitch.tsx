import { useState } from 'react';

import { t } from '../i18n';
import { ActionButton, ActionLink } from '../ui/controls';
import { type DemoAccount } from './props';

/**
 * Demo instances only (okf/ops/preview.md): sign in as another account with one click, to see what
 * each role sees. The server sends the accounts only there; without them nothing renders.
 */
export function DemoAccountList({ accounts, current }: { accounts: DemoAccount[]; current: number | null }) {
    return (
        <ul className="flex flex-col gap-1">
            {accounts
                .filter((account) => account.id !== current)
                .map((account) => (
                    <li key={account.id}>
                        <ActionLink
                            uiId={`demo.switch:${account.id}`}
                            label={account.name}
                            title={t('demo.switchTo', { name: account.email })}
                            href="/demo/switch"
                            method="post"
                            data={{ account: account.id }}
                            className="block w-full rounded-md px-3 py-1.5 text-left text-sm hover:bg-zinc-200 dark:hover:bg-zinc-800"
                        />
                    </li>
                ))}
        </ul>
    );
}

/** The switch in the shell: closed by default, a list of accounts when opened. */
export default function DemoSwitch({ accounts, current }: { accounts: DemoAccount[]; current: number | null }) {
    const [open, setOpen] = useState(false);
    if (accounts.length === 0) return null;
    return (
        <div className="rounded-md border border-dashed border-amber-400 p-1 dark:border-amber-600">
            <ActionButton
                uiId="demo.switch-toggle"
                label={t('demo.switchTitle')}
                expanded={open}
                onPress={() => setOpen(!open)}
                className="w-full rounded-md px-2 py-1.5 text-left text-sm font-medium hover:bg-zinc-200 dark:hover:bg-zinc-800"
            />
            {open && <DemoAccountList accounts={accounts} current={current} />}
        </div>
    );
}
