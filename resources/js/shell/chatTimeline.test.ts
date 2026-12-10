import { describe, expect, it } from 'vitest';

import {
    addMessage,
    addOlder,
    parseMessage,
    parseTimeline,
    position,
    refresh,
    type ChatMessage,
    type Timeline,
} from './chatTimeline';

function message(id: number, thread: string | null = null): ChatMessage {
    return { id, author_id: 7, author: 'Ada', body: `Nachricht ${id}`, thread, at: '2026-12-10T06:00:00Z' };
}

const empty: Timeline = { entries: [], more: false };

function shape(timeline: Timeline) {
    return timeline.entries.map((entry) =>
        entry.kind === 'message' ? [entry.id] : [entry.last.id, entry.artifact, entry.count],
    );
}

describe('chat timeline', () => {
    it('reads the server answer and drops entries of the wrong shape', () => {
        const timeline = parseTimeline({
            more: true,
            entries: [
                { kind: 'message', ...message(1), extra: 'x' },
                { kind: 'thread', artifact: 'WI-4', count: 2, last: message(3, 'WI-4') },
                { kind: 'thread', artifact: 'WI-5', count: 0, last: message(4, 'WI-5') },
                { kind: 'thread', artifact: 'WI-6', count: 1, last: { id: 5 } },
                { kind: 'message', ...message(6), id: 'x' },
                { kind: 'other', ...message(7) },
                null,
            ],
        });
        expect(timeline.more).toBe(true);
        expect(shape(timeline)).toEqual([[1], [3, 'WI-4', 2]]);
        expect(timeline.entries[0]).toEqual({ kind: 'message', ...message(1) });
        expect(parseTimeline(null)).toEqual(empty);
        expect(parseTimeline({ entries: 'x', more: 'yes' })).toEqual(empty);
    });

    it('reads a broadcast message', () => {
        expect(parseMessage({ ...message(2, 'WI-4'), secret: 1 })).toEqual(message(2, 'WI-4'));
        expect(parseMessage({ ...message(2), thread: 4 })).toBeNull();
        expect(parseMessage({ ...message(2), at: undefined })).toBeNull();
        expect(parseMessage({ ...message(2), author_id: 1.5 })).toBeNull();
        expect(parseMessage({ ...message(2), author_id: null, author: null })).toEqual({
            ...message(2),
            author_id: null,
            author: null,
        });
        expect(parseMessage({ ...message(2), author: 3 })).toBeNull();
        expect(parseMessage({ ...message(2), body: null })).toBeNull();
        expect(parseMessage(undefined)).toBeNull();
    });

    it('appends a live message once', () => {
        const once = addMessage(empty, message(1));
        expect(shape(once)).toEqual([[1]]);
        expect(addMessage(once, message(1))).toBe(once);
    });

    it('moves a thread block to its latest message with one more', () => {
        let timeline = parseTimeline({
            entries: [
                { kind: 'thread', artifact: 'WI-4', count: 2, last: message(2, 'WI-4') },
                { kind: 'message', ...message(3) },
            ],
        });
        timeline = addMessage(timeline, message(5, 'WI-4'));
        expect(shape(timeline)).toEqual([[3], [5, 'WI-4', 3]]);
        expect(addMessage(timeline, message(5, 'WI-4'))).toBe(timeline);
        expect(addMessage(timeline, message(4, 'WI-4'))).toBe(timeline);
        timeline = addMessage(timeline, message(6, 'ORG-1'));
        expect(shape(timeline)).toEqual([[3], [5, 'WI-4', 3], [6, 'ORG-1', 1]]);
    });

    it('keeps entries in the order of their position', () => {
        const timeline = addMessage(addMessage(empty, message(9)), message(4));
        expect(timeline.entries.map(position)).toEqual([4, 9]);
        expect(addMessage({ entries: [], more: true }, message(1)).more).toBe(true);
    });

    it('puts an older page in front once', () => {
        const newest: Timeline = { entries: [{ kind: 'message', ...message(5) }], more: true };
        const older: Timeline = {
            entries: [
                { kind: 'message', ...message(2) },
                { kind: 'thread', artifact: 'WI-4', count: 1, last: message(3, 'WI-4') },
                { kind: 'message', ...message(5) },
            ],
            more: false,
        };
        const both = addOlder(newest, older);
        expect(shape(both)).toEqual([[2], [3, 'WI-4', 1], [5]]);
        expect(both.more).toBe(false);
        const block: Timeline = {
            entries: [{ kind: 'thread', artifact: 'WI-4', count: 2, last: message(6, 'WI-4') }],
            more: true,
        };
        // The block shown already wins over its older state.
        expect(shape(addOlder(block, older))).toEqual([[2], [5], [6, 'WI-4', 2]]);
    });

    it('a reload keeps older pages in front of the newest one', () => {
        const newest: Timeline = {
            entries: [
                { kind: 'message', ...message(5) },
                { kind: 'message', ...message(6) },
            ],
            more: true,
        };
        expect(refresh(null, newest)).toBe(newest);
        const loaded: Timeline = {
            entries: [
                { kind: 'message', ...message(1) },
                { kind: 'message', ...message(5) },
            ],
            more: false,
        };
        const kept = refresh(loaded, newest);
        expect(shape(kept)).toEqual([[1], [5], [6]]);
        expect(kept.more).toBe(false);
        const same: Timeline = { entries: [{ kind: 'message', ...message(5) }], more: true };
        expect(refresh(same, newest)).toBe(newest);
        const none: Timeline = { entries: [], more: false };
        expect(refresh(loaded, none)).toBe(none);
    });
});
