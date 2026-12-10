import { router } from '@inertiajs/react';
import { useState, type FormEvent, type ReactNode } from 'react';

import { t } from '../../i18n';
import Page from '../../shell/Page';
import Shell from '../../shell/Shell';
import { entryPath, send, textOf } from '../../tickets/api';
import RoutingPanel from '../../tickets/RoutingPanel';
import { ActionButton, Alert, TextArea } from '../../ui/controls';

interface Entry {
    id: number;
    side: 'requester' | 'team';
    author_id: number | null;
    author: string | null;
    body: string;
    at: string;
}

interface Props {
    ticket: {
        id: number;
        ref: string;
        subject: string;
        status: string;
        desk: string | null;
        role: 'team' | 'requester';
        requester: { name: string | null; email: string | null };
        entries: Entry[];
    };
    limits: { body: number };
}

function authorOf(entry: Entry, ticket: Props['ticket']): string {
    if (entry.author !== null) return entry.author;
    if (entry.side === 'team') return t('tickets.teamSide');
    return ticket.requester.email ?? t('tickets.unknownRequester');
}

/** One ticket with its entries and the answer field (TKT-01..03, #49). */
export default function Show({ ticket, limits }: Props) {
    const [error, setError] = useState<string | null>(null);
    const [busy, setBusy] = useState(false);

    async function reply(event: FormEvent<HTMLFormElement>) {
        event.preventDefault();
        const element = event.currentTarget;
        const form = new FormData(element);
        setBusy(true);
        setError(null);
        try {
            await send('POST', entryPath(ticket.id), { body: textOf(form, 'body') });
            element.reset();
            router.reload();
        } catch (failure) {
            setError(t('tickets.failed', { message: (failure as Error).message }));
        }
        setBusy(false);
    }

    return (
        <Page title={`${ticket.ref} ${ticket.subject}`}>
            <p className="mb-4 flex flex-wrap gap-3 text-sm text-zinc-600 dark:text-zinc-400">
                {ticket.desk !== null && <span>{ticket.desk}</span>}
                <span>
                    {t('tickets.requester')}:{' '}
                    {ticket.requester.name ?? ticket.requester.email ?? t('tickets.unknownRequester')}
                </span>
                <span>
                    {t('tickets.status')}: {ticket.status === 'new' ? t('tickets.statusNew') : ticket.status}
                </span>
            </p>
            {ticket.role === 'team' && <RoutingPanel ticketId={ticket.id} />}
            <ol aria-label={ticket.ref} className="mb-6 flex flex-col gap-3">
                {ticket.entries.map((entry) => (
                    <li
                        key={entry.id}
                        className={`rounded-md border p-3 ${
                            entry.side === 'team'
                                ? 'border-sky-300 dark:border-sky-700'
                                : 'border-zinc-300 dark:border-zinc-700'
                        }`}
                    >
                        <p className="mb-1 flex flex-wrap gap-3 text-sm text-zinc-600 dark:text-zinc-400">
                            <span className="font-medium">{authorOf(entry, ticket)}</span>
                            <span>{new Date(entry.at).toLocaleString('de-DE')}</span>
                        </p>
                        <p className="whitespace-pre-wrap">{entry.body}</p>
                    </li>
                ))}
            </ol>
            <form onSubmit={(event) => void reply(event)} className="flex max-w-2xl flex-col gap-3">
                <label className="block text-sm">
                    {t('tickets.reply')}
                    <TextArea
                        uiId="tickets.reply"
                        label={t('tickets.reply')}
                        labelled
                        name="body"
                        maxLength={limits.body}
                        rows={4}
                        required
                        className="mt-1 block w-full rounded-md border border-zinc-300 bg-white px-3 py-2 dark:border-zinc-600 dark:bg-zinc-900"
                    />
                </label>
                {error !== null && <Alert>{error}</Alert>}
                <ActionButton
                    uiId="tickets.send-reply"
                    label={t('tickets.sendReply')}
                    type="submit"
                    disabledReason={busy ? t('ui.busy') : null}
                    className="self-start rounded-md bg-sky-700 px-4 py-2 font-medium text-white hover:bg-sky-800 disabled:opacity-60"
                />
            </form>
        </Page>
    );
}

Show.layout = (page: ReactNode) => <Shell>{page}</Shell>;
