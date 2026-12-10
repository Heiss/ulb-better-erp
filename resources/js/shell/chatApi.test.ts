import { describe, expect, it } from 'vitest';

import {
    LoadError,
    addOlderToThread,
    addToThread,
    errorText,
    failureOf,
    parseThread,
    postPath,
    refreshThread,
    threadPath,
    timelinePath,
    xsrfToken,
} from './chatApi';
import type { ChatMessage } from './chatTimeline';

function message(id: number, thread: string | null = 'WI-4'): ChatMessage {
    return { id, author_id: 7, author: 'Ada', body: `Nachricht ${id}`, thread, at: '2026-12-10T06:00:00Z' };
}

describe('chat api', () => {
    it('builds the paths of the commands', () => {
        expect(timelinePath(3)).toBe('/api/spaces/3/chat');
        expect(threadPath(3, 'WI-4')).toBe('/api/spaces/3/chat/threads/WI-4');
        expect(threadPath(3, 'a/b')).toBe('/api/spaces/3/chat/threads/a%2Fb');
        expect(postPath(3)).toBe('/api/spaces/3/chat/messages');
        expect(timelinePath(3, 9)).toBe('/api/spaces/3/chat?before=9');
        expect(threadPath(3, 'WI-4', 9)).toBe('/api/spaces/3/chat/threads/WI-4?before=9');
    });

    it('reads the XSRF token from the cookies', () => {
        expect(xsrfToken('a=1; XSRF-TOKEN=ab%3Dc; b=2')).toBe('ab=c');
        expect(xsrfToken('XSRF-TOKEN=x')).toBe('x');
        expect(xsrfToken('MY-XSRF-TOKEN=x')).toBeNull();
        expect(xsrfToken('')).toBeNull();
    });

    it('reads a thread and drops messages of the wrong shape', () => {
        expect(parseThread({ artifact: 'WI-4', messages: [message(1), { id: 'x' }], more: true })).toEqual({
            artifact: 'WI-4',
            messages: [message(1)],
            more: true,
        });
        expect(parseThread(null)).toEqual({ artifact: '', messages: [], more: false });
        expect(parseThread({ artifact: 3, messages: 'x', more: 1 })).toEqual({
            artifact: '',
            messages: [],
            more: false,
        });
    });

    it('adds a live message to its open thread once and in order', () => {
        const thread = { artifact: 'WI-4', messages: [message(1), message(5)], more: false };
        expect(addToThread(thread, message(3)).messages.map((m) => m.id)).toEqual([1, 3, 5]);
        expect(addToThread(thread, message(5))).toBe(thread);
        expect(addToThread(thread, message(6, 'WI-5'))).toBe(thread);
        expect(addToThread(thread, message(6, null))).toBe(thread);
    });

    it('turns a failed answer into the text a person reads', () => {
        expect(errorText({ message: 'x', errors: { body: ['Die Nachricht ist leer.'] } }, 422)).toBe(
            'Die Nachricht ist leer.',
        );
        expect(errorText({ errors: { body: [3] }, message: 'Verboten' }, 403)).toBe('Verboten');
        expect(errorText({ message: '' }, 429)).toBe('HTTP 429');
        expect(errorText(null, 500)).toBe('HTTP 500');
    });

    it('tells a switched-off chat from a load failure', () => {
        expect(failureOf(new LoadError('/x', 403))).toBe('off');
        expect(failureOf(new LoadError('/x', 404))).toBe('failed');
        expect(failureOf(new Error('network'))).toBe('failed');
        expect(new LoadError('/x', 500).message).toBe('/x: 500');
    });

    it('puts older thread pages in front and keeps them on reload', () => {
        const thread = { artifact: 'WI-4', messages: [message(5), message(6)], more: true };
        const older = { artifact: 'WI-4', messages: [message(2), message(5)], more: false };
        const both = addOlderToThread(thread, older);
        expect(both.messages.map((m) => m.id)).toEqual([2, 5, 6]);
        expect(both.more).toBe(false);
        expect(refreshThread(null, thread)).toBe(thread);
        const reloaded = refreshThread(both, { artifact: 'WI-4', messages: [message(6), message(7)], more: true });
        expect(reloaded.messages.map((m) => m.id)).toEqual([2, 5, 6, 7]);
        expect(reloaded.more).toBe(false);
        const fresh = { artifact: 'WI-4', messages: [message(1)], more: false };
        expect(refreshThread(thread, fresh)).toBe(fresh);
        const empty = { artifact: 'WI-4', messages: [], more: false };
        expect(refreshThread(thread, empty)).toBe(empty);
    });
});
