// The chat's REST calls (the same commands MCP offers), signed in by the session cookie.
import { parseMessage, parseTimeline, type ChatMessage, type Timeline } from './chatTimeline';

export interface Thread {
    artifact: string;
    messages: ChatMessage[];
    more: boolean;
}

/** The session's XSRF token from its cookie, sent back as header on writes. */
export function xsrfToken(cookie: string): string | null {
    const found = cookie
        .split(';')
        .map((part) => part.trim())
        .find((part) => part.startsWith('XSRF-TOKEN='));
    return found ? decodeURIComponent(found.slice('XSRF-TOKEN='.length)) : null;
}

function page(before: number | null): string {
    return before === null ? '' : `?before=${before}`;
}

export function timelinePath(spaceId: number, before: number | null = null): string {
    return `/api/spaces/${spaceId}/chat${page(before)}`;
}

export function threadPath(spaceId: number, artifact: string, before: number | null = null): string {
    return `/api/spaces/${spaceId}/chat/threads/${encodeURIComponent(artifact)}${page(before)}`;
}

/** A failed read; `status` 403 means the chat is switched off for the space. */
export class LoadError extends Error {
    constructor(
        readonly path: string,
        readonly status: number,
    ) {
        super(`${path}: ${status}`);
    }
}

/** Puts an older page of a thread in front, each message once. */
export function addOlderToThread(thread: Thread, older: Thread): Thread {
    const shown = new Set(thread.messages.map((message) => message.id));
    return {
        ...thread,
        messages: [...older.messages.filter((message) => !shown.has(message.id)), ...thread.messages],
        more: older.more,
    };
}

export function postPath(spaceId: number): string {
    return `/api/spaces/${spaceId}/chat/messages`;
}

/** The thread from the server's answer; messages of the wrong shape are left out. */
export function parseThread(value: unknown): Thread {
    const raw = (value ?? {}) as {
        artifact?: unknown;
        messages?: unknown;
        more?: unknown;
    };
    const messages = Array.isArray(raw.messages)
        ? raw.messages.flatMap((item: unknown) => {
              const message = parseMessage(item);
              return message ? [message] : [];
          })
        : [];
    return {
        artifact: typeof raw.artifact === 'string' ? raw.artifact : '',
        messages,
        more: raw.more === true,
    };
}

/** Adds a live message to an open thread once, in id order. */
export function addToThread(thread: Thread, message: ChatMessage): Thread {
    if (message.thread !== thread.artifact || thread.messages.some((known) => known.id === message.id)) return thread;
    return {
        ...thread,
        messages: [...thread.messages, message].sort((a, b) => a.id - b.id),
    };
}

async function getJson(path: string): Promise<unknown> {
    const response = await fetch(path, {
        headers: { accept: 'application/json' },
        credentials: 'same-origin',
    });
    if (!response.ok) throw new LoadError(path, response.status);
    return response.json();
}

export async function loadTimeline(spaceId: number, before: number | null = null): Promise<Timeline> {
    return parseTimeline(await getJson(timelinePath(spaceId, before)));
}

export async function loadThread(spaceId: number, artifact: string, before: number | null = null): Promise<Thread> {
    return parseThread(await getJson(threadPath(spaceId, artifact, before)));
}

/** What a failed read shows: switched off (403) or a load failure. */
export function failureOf(error: unknown): 'off' | 'failed' {
    return error instanceof LoadError && error.status === 403 ? 'off' : 'failed';
}

/** Sends a message with the ids of the persons it mentions (CHT-05); the answer is the stored message, or the server's error text. */
export async function postMessage(
    spaceId: number,
    body: string,
    thread: string | null,
    mentions: number[] = [],
): Promise<{ message: ChatMessage } | { error: string }> {
    const token = xsrfToken(document.cookie);
    const response = await fetch(postPath(spaceId), {
        method: 'POST',
        credentials: 'same-origin',
        headers: {
            accept: 'application/json',
            'content-type': 'application/json',
            ...(token ? { 'x-xsrf-token': token } : {}),
        },
        body: JSON.stringify({
            body,
            ...(thread === null ? {} : { thread }),
            ...(mentions.length === 0 ? {} : { mentions }),
        }),
    });
    const answer = (await response.json().catch(() => null)) as unknown;
    const message = response.ok ? parseMessage(answer) : null;
    if (message) return { message };
    return { error: errorText(answer, response.status) };
}

/** The text a person reads when a write fails: the server's field error or message, else the status. */
export function errorText(answer: unknown, status: number): string {
    const raw = (answer ?? {}) as {
        message?: unknown;
        errors?: Record<string, unknown>;
    };
    const field =
        raw.errors &&
        Object.values(raw.errors)
            .flat()
            .find((text) => typeof text === 'string');
    if (typeof field === 'string') return field;
    if (typeof raw.message === 'string' && raw.message !== '') return raw.message;
    return `HTTP ${status}`;
}

/** The newest page of a thread loaded again: older messages loaded before stay in front. */
export function refreshThread(current: Thread | null, newest: Thread): Thread {
    if (current === null || newest.messages.length === 0) return newest;
    const first = newest.messages[0].id;
    const older = current.messages.filter((message) => message.id < first);
    return older.length === 0
        ? newest
        : {
              ...newest,
              messages: [...older, ...newest.messages],
              more: current.more,
          };
}
