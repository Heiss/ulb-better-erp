import { useCallback, useEffect, useState } from 'react';

import { t } from '../i18n';
import { ActionButton, Alert } from '../ui/controls';
import { assignmentPath, call, holderText, routePath, routingPath, type Routing, type Target } from './routing';

const button =
    'rounded-md border border-zinc-400 px-3 py-1 hover:bg-zinc-100 disabled:opacity-60 dark:hover:bg-zinc-800';

/**
 * Distribution of one ticket for the service team (#52, TKT-10): who holds it, take it or give it back,
 * push it to another team (the department head), and the suggestions of other bundles (ai-agent).
 */
export default function RoutingPanel({ ticketId }: { ticketId: number }) {
    const [routing, setRouting] = useState<Routing | null>(null);
    const [notice, setNotice] = useState<string | null>(null);
    const [error, setError] = useState<string | null>(null);
    const [busy, setBusy] = useState(false);

    const load = useCallback(async () => {
        try {
            setRouting((await call('GET', routingPath(ticketId))) as Routing);
        } catch (failure) {
            setError(t('ticketRouting.failed', { message: (failure as Error).message }));
        }
    }, [ticketId]);

    useEffect(() => {
        void load();
    }, [load]);

    async function act(method: 'POST' | 'DELETE', path: string, body?: object, done?: string) {
        setBusy(true);
        setError(null);
        setNotice(null);
        try {
            await call(method, path, body);
            if (done !== undefined) setNotice(done);
            await load();
        } catch (failure) {
            setError(t('ticketRouting.failed', { message: (failure as Error).message }));
        }
        setBusy(false);
    }

    function push(target: Target) {
        void act(
            'POST',
            routePath(ticketId),
            { to_space_id: target.space_id },
            t('ticketRouting.routed', { space: target.name }),
        );
    }

    const waiting = busy ? t('ui.busy') : null;

    return (
        <section
            aria-labelledby="ticket-routing"
            className="mb-6 rounded-md border border-zinc-300 p-3 dark:border-zinc-700"
        >
            <h2 id="ticket-routing" className="mb-2 text-lg font-semibold">
                {t('ticketRouting.title')}
            </h2>
            {routing !== null && (
                <>
                    <p className="mb-2">
                        {holderText(routing, {
                            free: t('ticketRouting.free'),
                            mine: t('ticketRouting.mine'),
                            hidden: t('ticketRouting.hidden'),
                            to: (name) => t('ticketRouting.heldBy', { name }),
                        })}
                    </p>
                    <div className="mb-2 flex flex-wrap gap-2">
                        {routing.may_take && (
                            <ActionButton
                                uiId="tickets.take"
                                label={t('ticketRouting.take')}
                                disabledReason={waiting}
                                onPress={() => void act('POST', assignmentPath(ticketId), {})}
                                className={button}
                            />
                        )}
                        {routing.may_release && (
                            <ActionButton
                                uiId="tickets.release"
                                label={t('ticketRouting.release')}
                                disabledReason={waiting}
                                onPress={() => void act('DELETE', assignmentPath(ticketId))}
                                className={button}
                            />
                        )}
                    </div>
                    {routing.targets.length > 0 && (
                        <div className="mb-2">
                            <h3 className="text-sm font-medium">{t('ticketRouting.targets')}</h3>
                            <div className="flex flex-wrap gap-2">
                                {routing.targets.map((target) => (
                                    <ActionButton
                                        key={target.space_id}
                                        uiId={`tickets.route:${target.space_id}`}
                                        label={t('ticketRouting.routeTo', { space: target.name })}
                                        disabledReason={waiting}
                                        onPress={() => push(target)}
                                        className={button}
                                    />
                                ))}
                            </div>
                        </div>
                    )}
                    {routing.suggestions.length > 0 && (
                        <div>
                            <h3 className="text-sm font-medium">{t('ticketRouting.suggestions')}</h3>
                            <ul aria-label={t('ticketRouting.suggestions')} className="text-sm">
                                {routing.suggestions.map((suggestion, index) => (
                                    <li key={index}>
                                        {suggestion.space !== null &&
                                            t('ticketRouting.suggestionSpace', { space: suggestion.space })}{' '}
                                        {suggestion.assignee !== null &&
                                            t('ticketRouting.suggestionPerson', { name: suggestion.assignee })}{' '}
                                        – {suggestion.reason} ({suggestion.source})
                                    </li>
                                ))}
                            </ul>
                        </div>
                    )}
                </>
            )}
            {notice !== null && (
                <p role="status" className="text-sm text-zinc-700 dark:text-zinc-300">
                    {notice}
                </p>
            )}
            {error !== null && <Alert>{error}</Alert>}
        </section>
    );
}
