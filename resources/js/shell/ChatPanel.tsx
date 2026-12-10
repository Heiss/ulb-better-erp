import { useCallback, useEffect, useState, type FormEvent } from 'react';

import { t } from '../i18n';
import RefText from '../references/RefText';
import { ActionButton, Alert, Field, FieldError } from '../ui/controls';
import {
    addOlderToThread,
    addToThread,
    failureOf,
    loadThread,
    loadTimeline,
    postMessage,
    refreshThread,
    type Thread,
} from './chatApi';
import { addMessage, addOlder, parseMessage, position, refresh, type ChatMessage, type Timeline } from './chatTimeline';
import { LiveChannel, useLiveEnabled } from './live';
import type { ChatTarget } from './chat';
import { primaryAction } from '../ui/surfaces';

/** Without live delivery the chat reloads on this timer (local and CI). */
const RELOAD_MS = 15_000;

/**
 * With live delivery it still reloads, slowly: a reader who may not subscribe (RCH-02, sees the
 * space but not the persons of its team) gets new messages this way.
 */
const LIVE_RELOAD_MS = 60_000;

/** The broadcast event of a new message, as the bundle names it. */
export const MESSAGE_EVENT = '.chat.message';

/**
 * The content of the chat column (CHT-01): the space chat with threads as expandable blocks, or,
 * on an artifact's page, that artifact's thread. New messages arrive over the space's channel.
 */
export default function ChatPanel({ target }: { target: ChatTarget | null }) {
    if (target === null) return <p className="text-zinc-600 dark:text-zinc-300">{t('chat.noSpace')}</p>;
    return target.thread === null ? (
        <SpaceChat key={target.spaceId} spaceId={target.spaceId} />
    ) : (
        <ThreadView key={`${target.spaceId}:${target.thread}`} spaceId={target.spaceId} artifact={target.thread} />
    );
}

type Failure = 'off' | 'failed' | null;

function useLive(spaceId: number, reload: () => void, onMessage: (message: ChatMessage) => void, off: boolean) {
    const liveEnabled = useLiveEnabled();
    useEffect(() => {
        // Switched off: nothing to reload until the page changes.
        if (off) return;
        const timer = window.setInterval(reload, liveEnabled ? LIVE_RELOAD_MS : RELOAD_MS);
        return () => window.clearInterval(timer);
    }, [reload, off, liveEnabled]);
    const onEvent = useCallback(
        (payload: unknown) => {
            const message = parseMessage(payload);
            if (message) onMessage(message);
        },
        [onMessage],
    );
    return liveEnabled && !off ? (
        <LiveChannel channel={`spaces.${spaceId}.chat`} event={MESSAGE_EVENT} onEvent={onEvent} />
    ) : null;
}

function Notice({ failure }: { failure: Failure }) {
    if (failure === 'off') return <p className="text-zinc-600 dark:text-zinc-300">{t('chat.off')}</p>;
    if (failure === 'failed') return <Alert>{t('chat.loadFailed')}</Alert>;
    return null;
}

function Older({ uiId, onPress }: { uiId: string; onPress: () => void }) {
    return (
        <li>
            <ActionButton
                uiId={uiId}
                label={t('chat.older')}
                onPress={onPress}
                className="rounded px-2 py-1 text-xs underline hover:bg-zinc-100 dark:hover:bg-zinc-800"
            />
        </li>
    );
}

function SpaceChat({ spaceId }: { spaceId: number }) {
    const [timeline, setTimeline] = useState<Timeline | null>(null);
    const [failure, setFailure] = useState<Failure>(null);
    const [open, setOpen] = useState<string | null>(null);
    const reload = useCallback(() => {
        loadTimeline(spaceId).then(
            (loaded) => {
                setTimeline((current) => refresh(current, loaded));
                setFailure(null);
            },
            (error: unknown) => setFailure(failureOf(error)),
        );
    }, [spaceId]);
    useEffect(reload, [reload]);
    const onMessage = useCallback((message: ChatMessage) => {
        setTimeline((current) => (current ? addMessage(current, message) : current));
    }, []);
    const loadOlder = () => {
        const first = timeline?.entries[0];
        if (!first) return;
        loadTimeline(spaceId, position(first)).then(
            (older) => setTimeline((current) => (current ? addOlder(current, older) : current)),
            (error: unknown) => setFailure(failureOf(error)),
        );
    };
    const live = useLive(spaceId, reload, onMessage, failure === 'off');
    if (failure === 'off') return <Notice failure={failure} />;

    return (
        <div className="flex h-full flex-col gap-3" data-chat-space={spaceId}>
            {live}
            <Notice failure={failure} />
            {timeline === null ? (
                failure === null && <p className="text-zinc-600 dark:text-zinc-300">{t('chat.loading')}</p>
            ) : timeline.entries.length === 0 ? (
                <p className="text-zinc-600 dark:text-zinc-300">{t('chat.empty')}</p>
            ) : (
                <ol className="flex flex-col gap-2" aria-label={t('chat.title')}>
                    {timeline.more && <Older uiId="chat.older" onPress={loadOlder} />}
                    {timeline.entries.map((entry) =>
                        entry.kind === 'message' ? (
                            <li key={`m${entry.id}`}>
                                <MessageView message={entry} />
                            </li>
                        ) : (
                            <li key={`t${entry.artifact}`} data-chat-thread={entry.artifact}>
                                <ThreadBlock
                                    spaceId={spaceId}
                                    artifact={entry.artifact}
                                    count={entry.count}
                                    last={entry.last}
                                    open={open === entry.artifact}
                                    onToggle={() => setOpen(open === entry.artifact ? null : entry.artifact)}
                                    onPosted={onMessage}
                                />
                            </li>
                        ),
                    )}
                </ol>
            )}
            <Composer spaceId={spaceId} thread={null} onSent={onMessage} />
        </div>
    );
}

function ThreadBlock({
    spaceId,
    artifact,
    count,
    last,
    open,
    onToggle,
    onPosted,
}: {
    spaceId: number;
    artifact: string;
    count: number;
    last: ChatMessage;
    open: boolean;
    onToggle: () => void;
    onPosted: (message: ChatMessage) => void;
}) {
    // The button's name is its visible text (WCAG 2.5.3); the state is `aria-expanded`.
    const label = `${t('chat.thread', { artifact })} · ${
        count === 1 ? t('chat.threadOne') : t('chat.threadCount', { count: String(count) })
    }`;
    return (
        <div className="rounded-md border border-zinc-300 dark:border-zinc-600">
            <ActionButton
                uiId={`chat.thread:${artifact}`}
                label={label}
                expanded={open}
                onPress={onToggle}
                className="w-full p-2 text-left font-semibold hover:bg-zinc-100 dark:hover:bg-zinc-800"
            />
            {open ? (
                <div className="border-t border-zinc-300 p-2 dark:border-zinc-600">
                    <ThreadView spaceId={spaceId} artifact={artifact} onPosted={onPosted} />
                </div>
            ) : (
                <p className="line-clamp-2 px-2 pb-2 text-zinc-700 dark:text-zinc-300">
                    {last.author ?? t('chat.someone')}: {last.body}
                </p>
            )}
        </div>
    );
}

function ThreadView({
    spaceId,
    artifact,
    onPosted,
}: {
    spaceId: number;
    artifact: string;
    /** The space chat around an expanded block: its block counts the new message too. */
    onPosted?: (message: ChatMessage) => void;
}) {
    const [thread, setThread] = useState<Thread | null>(null);
    const [failure, setFailure] = useState<Failure>(null);
    const reload = useCallback(() => {
        loadThread(spaceId, artifact).then(
            (loaded) => {
                setThread((current) => refreshThread(current, loaded));
                setFailure(null);
            },
            (error: unknown) => setFailure(failureOf(error)),
        );
    }, [spaceId, artifact]);
    useEffect(reload, [reload]);
    const onMessage = useCallback((message: ChatMessage) => {
        setThread((current) => (current ? addToThread(current, message) : current));
    }, []);
    const loadOlder = () => {
        const first = thread?.messages[0];
        if (!first) return;
        loadThread(spaceId, artifact, first.id).then(
            (older) => setThread((current) => (current ? addOlderToThread(current, older) : current)),
            (error: unknown) => setFailure(failureOf(error)),
        );
    };
    const live = useLive(spaceId, reload, onMessage, failure === 'off');
    if (failure === 'off') return <Notice failure={failure} />;

    return (
        <div className="flex flex-col gap-2" data-chat-open-thread={artifact}>
            {live}
            <h3 className="font-semibold">{t('chat.thread', { artifact })}</h3>
            <Notice failure={failure} />
            {thread === null ? (
                failure === null && <p className="text-zinc-600 dark:text-zinc-300">{t('chat.loading')}</p>
            ) : thread.messages.length === 0 ? (
                <p className="text-zinc-600 dark:text-zinc-300">{t('chat.empty')}</p>
            ) : (
                <ol className="flex flex-col gap-2" aria-label={t('chat.thread', { artifact })}>
                    {thread.more && <Older uiId={`chat.older:${artifact}`} onPress={loadOlder} />}
                    {thread.messages.map((message) => (
                        <li key={message.id}>
                            <MessageView message={message} />
                        </li>
                    ))}
                </ol>
            )}
            <Composer
                spaceId={spaceId}
                thread={artifact}
                onSent={(message) => {
                    onMessage(message);
                    onPosted?.(message);
                }}
            />
        </div>
    );
}

function MessageView({ message }: { message: ChatMessage }) {
    const at = new Date(message.at);
    return (
        <article className="flex flex-col" data-chat-message={message.id}>
            <span className="text-xs text-zinc-600 dark:text-zinc-300">
                <span className="font-semibold">{message.author ?? t('chat.someone')}</span>{' '}
                <time dateTime={message.at}>
                    {Number.isNaN(at.getTime())
                        ? message.at
                        : at.toLocaleString('de-DE', { dateStyle: 'short', timeStyle: 'short' })}
                </time>
            </span>
            <p className="break-words whitespace-pre-wrap">
                <RefText text={message.body} />
            </p>
        </article>
    );
}

function Composer({
    spaceId,
    thread,
    onSent,
}: {
    spaceId: number;
    thread: string | null;
    onSent: (message: ChatMessage) => void;
}) {
    const [body, setBody] = useState('');
    const [error, setError] = useState<string | null>(null);
    const [sending, setSending] = useState(false);
    const label = thread === null ? t('chat.message') : t('chat.reply', { artifact: thread });
    const submit = (event: FormEvent) => {
        event.preventDefault();
        setSending(true);
        postMessage(spaceId, body, thread)
            .then((answer) => {
                if ('message' in answer) {
                    onSent(answer.message);
                    setBody('');
                    setError(null);
                } else {
                    setError(answer.error);
                }
            })
            .catch(() => setError(t('chat.loadFailed')))
            .finally(() => setSending(false));
    };
    return (
        <form onSubmit={submit} className="mt-auto flex flex-col gap-1">
            <div className="flex gap-2">
                <Field
                    uiId={thread === null ? 'chat.body' : `chat.body:${thread}`}
                    label={label}
                    error={error}
                    errorId={thread === null ? 'chat.body-error' : `chat.body-error:${thread}`}
                    value={body}
                    onChange={(event) => setBody(event.currentTarget.value)}
                    required
                    className="min-w-0 flex-1 rounded border border-zinc-300 px-2 py-1 dark:border-zinc-600 dark:bg-zinc-800"
                />
                <ActionButton
                    uiId={thread === null ? 'chat.send' : `chat.send:${thread}`}
                    label={t('chat.send')}
                    type="submit"
                    disabledReason={sending ? t('chat.loading') : null}
                    className={`${primaryAction} px-3 py-1`}
                />
            </div>
            <FieldError
                id={thread === null ? 'chat.body-error' : `chat.body-error:${thread}`}
                error={error}
                className="text-xs"
            />
        </form>
    );
}
