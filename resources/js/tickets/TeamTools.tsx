import { router } from '@inertiajs/react';
import { useState, type FormEvent } from 'react';

import { t } from '../i18n';
import { ActionButton, Field } from '../ui/controls';
import { send } from './api';
import { deadlinePath, fromLocalInput, isStatus, statusPath, toLocalInput, type Status } from './handling';

export interface Deadline {
    at: string;
    source: 'sla' | 'manual';
}

interface Props {
    ticketId: number;
    status: string;
    statuses: string[];
    deadline: Deadline | null;
    overdue: boolean;
}

const input = 'mt-1 block rounded-md border border-zinc-300 bg-white px-3 py-2 dark:border-zinc-600 dark:bg-zinc-900';

export function statusLabel(status: string): string {
    return isStatus(status) ? t(`ticketHandling.status.${status}`) : status;
}

export function deadlineLabel(deadline: Deadline | null): string {
    if (deadline === null) return t('ticketHandling.noDeadline');
    const at = new Date(deadline.at).toLocaleString('de-DE');
    return deadline.source === 'manual'
        ? t('ticketHandling.deadlineManual', { at })
        : t('ticketHandling.deadlineSla', { at });
}

/** The service team's status and deadline of a ticket (#50, TKT-05). */
export default function TeamTools({ ticketId, status, statuses, deadline, overdue }: Props) {
    const [error, setError] = useState<string | null>(null);
    const [busy, setBusy] = useState(false);

    async function write(method: 'PUT', path: string, body: object) {
        setBusy(true);
        setError(null);
        try {
            await send(method, path, body);
            router.reload();
        } catch (failure) {
            setError(t('tickets.failed', { message: (failure as Error).message }));
        }
        setBusy(false);
    }

    function saveDeadline(event: FormEvent<HTMLFormElement>) {
        event.preventDefault();
        const value = new FormData(event.currentTarget).get('due_at');
        const dueAt = fromLocalInput(typeof value === 'string' ? value : '');
        if (dueAt === undefined) {
            setError(t('ticketHandling.deadlineInvalid'));
            return;
        }
        void write('PUT', deadlinePath(ticketId), { due_at: dueAt });
    }

    const reason = busy ? t('ui.busy') : null;
    return (
        <section aria-labelledby="ticket-handling" className="mb-6 flex flex-col gap-3">
            <h2 id="ticket-handling" className="text-lg font-semibold">
                {t('ticketHandling.statusGroup')}
            </h2>
            <div role="group" aria-labelledby="ticket-handling" className="flex flex-wrap gap-2">
                {statuses.filter(isStatus).map((value: Status) => (
                    <ActionButton
                        key={value}
                        uiId={`tickets.status:${value}`}
                        label={t('ticketHandling.setStatus', { status: statusLabel(value) })}
                        checked={value === status}
                        disabledReason={reason}
                        onPress={() => void write('PUT', statusPath(ticketId), { status: value })}
                        className="rounded-md border border-zinc-400 px-3 py-1 aria-checked:bg-sky-100 dark:aria-checked:bg-sky-900"
                    >
                        {statusLabel(value)}
                    </ActionButton>
                ))}
            </div>
            <p className={overdue ? 'font-medium text-red-700 dark:text-red-300' : 'text-zinc-700 dark:text-zinc-300'}>
                {deadlineLabel(deadline)}
                {overdue && ` – ${t('ticketHandling.overdue')}`}
            </p>
            <form onSubmit={saveDeadline} className="flex flex-wrap items-end gap-2">
                <label className="block text-sm">
                    {t('ticketHandling.deadlineField')}{' '}
                    <span className="text-zinc-600 dark:text-zinc-400">({t('ticketHandling.deadlineFormat')})</span>
                    <Field
                        uiId="tickets.deadline"
                        label={t('ticketHandling.deadlineField')}
                        labelled
                        name="due_at"
                        placeholder={t('ticketHandling.deadlineFormat')}
                        defaultValue={deadline?.source === 'manual' ? toLocalInput(deadline.at) : ''}
                        className={input}
                    />
                </label>
                <ActionButton
                    uiId="tickets.deadline-save"
                    label={t('ticketHandling.deadlineSave')}
                    type="submit"
                    disabledReason={reason}
                    className="rounded-md bg-sky-700 px-4 py-2 font-medium text-white hover:bg-sky-800 disabled:opacity-60"
                />
                {deadline?.source === 'manual' && (
                    <ActionButton
                        uiId="tickets.deadline-clear"
                        label={t('ticketHandling.deadlineClear')}
                        disabledReason={reason}
                        onPress={() => void write('PUT', deadlinePath(ticketId), { due_at: null })}
                        className="rounded-md border border-zinc-400 px-3 py-2"
                    />
                )}
            </form>
            {error !== null && (
                <p role="alert" className="text-sm text-red-700 dark:text-red-300">
                    {error}
                </p>
            )}
        </section>
    );
}
