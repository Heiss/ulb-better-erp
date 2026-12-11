import { describe, expect, it } from 'vitest';

import { markedRead, parseMentions, unread } from './chatMentions';

const message = {
    id: 5,
    author_id: 1,
    author: 'Ada',
    body: '@Grace Hopper hallo',
    thread: null,
    at: '2026-12-11T08:00:00Z',
};

describe('mentions', () => {
    it('reads the list of chat.mentions.index and leaves out broken entries', () => {
        const list = parseMentions([
            { id: 9, space_id: 3, space: 'Discovery', message, read: false },
            {
                id: 8,
                space_id: 3,
                space: 'Discovery',
                message: { ...message, author: null, author_id: null },
                read: true,
            },
            { id: 'x', space_id: 3, message },
            { id: 7, space_id: 3, message: { id: 1 } },
        ]);
        expect(list.map((mention) => [mention.id, mention.space, mention.read])).toEqual([
            [9, 'Discovery', false],
            [8, 'Discovery', true],
        ]);
        expect(list[1].message.author).toBeNull();
        expect(parseMentions(null)).toEqual([]);
        expect(parseMentions([{ id: 1, space_id: 2, message }])[0].space).toBe('');
    });

    it('counts unread ones and marks one read', () => {
        const list = parseMentions([
            { id: 9, space_id: 3, space: 'D', message, read: false },
            { id: 8, space_id: 3, space: 'D', message, read: false },
        ]);
        expect(unread(list)).toBe(2);
        const after = markedRead(list, 9);
        expect(unread(after)).toBe(1);
        expect(after.find((mention) => mention.id === 9)?.read).toBe(true);
        expect(list[0].read).toBe(false);
    });
});
