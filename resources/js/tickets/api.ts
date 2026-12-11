// The tickets' writes over REST (the same commands MCP offers), signed in by the session cookie.

/** The session's XSRF token from its cookie, sent back as header on writes. */
export function xsrfToken(cookie: string): string | null {
    const found = cookie
        .split(';')
        .map((part) => part.trim())
        .find((part) => part.startsWith('XSRF-TOKEN='));
    return found ? decodeURIComponent(found.slice('XSRF-TOKEN='.length)) : null;
}

export function storePath(deskId: number): string {
    return `/api/ticket-desks/${deskId}/tickets`;
}

export function deskPath(spaceId: number): string {
    return `/api/spaces/${spaceId}/tickets/desk`;
}

export function entryPath(ticketId: number): string {
    return `/api/tickets/${ticketId}/entries`;
}

/** A refused write with the server's message. */
export class WriteError extends Error {
    constructor(
        readonly status: number,
        message: string,
    ) {
        super(message);
    }
}

/** The message of a refused write: the server's text, else the status. */
export function messageOf(status: number, body: unknown): string {
    const message = (body ?? {}) as { message?: unknown };
    return typeof message.message === 'string' && message.message !== '' ? message.message : `HTTP ${status}`;
}

/** Sends `body` as JSON; resolves with the answer, rejects with a `WriteError`. */
export async function send(method: 'POST' | 'PUT' | 'DELETE', path: string, body: object): Promise<unknown> {
    const headers: Record<string, string> = { accept: 'application/json', 'content-type': 'application/json' };
    const token = xsrfToken(document.cookie);
    if (token !== null) headers['x-xsrf-token'] = token;
    const response = await fetch(path, {
        method,
        headers,
        credentials: 'same-origin',
        body: JSON.stringify(body),
    });
    const answer: unknown = await response.json().catch(() => null);
    if (!response.ok) throw new WriteError(response.status, messageOf(response.status, answer));
    return answer;
}

/** The text of a form field, empty when missing or a file. */
export function textOf(form: FormData, name: string): string {
    const value = form.get(name);
    return typeof value === 'string' ? value : '';
}
