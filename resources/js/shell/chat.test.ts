import { describe, expect, it } from 'vitest';

import { memoryStore } from './storage';

import {
    CHAT_KEY,
    CHAT_SPACE_KEY,
    NARROW_WIDTH,
    chatOpen,
    chatTargetOf,
    storeChatOpen,
    storeChatSpace,
    storedChatSpace,
} from './chat';

describe('chat column', () => {
    it('starts open on wide screens and collapsed on narrow ones', () => {
        expect(chatOpen(memoryStore(), NARROW_WIDTH)).toBe(true);
        expect(chatOpen(memoryStore(), NARROW_WIDTH - 1)).toBe(false);
    });

    it('keeps the stored choice regardless of width', () => {
        expect(chatOpen(memoryStore({ [CHAT_KEY]: 'closed' }), 1920)).toBe(false);
        expect(chatOpen(memoryStore({ [CHAT_KEY]: 'open' }), 320)).toBe(true);
    });

    it('stores the choice', () => {
        const store = memoryStore();
        storeChatOpen(store, false);
        expect(chatOpen(store, 1920)).toBe(false);
    });
});

describe('chat target', () => {
    it('follows the page: a named chat with its thread, else the space page', () => {
        expect(chatTargetOf({ chat: { space_id: 4, thread: 'WI-405' } }, '9', [9])).toEqual({
            spaceId: 4,
            thread: 'WI-405',
            artifact: 'WI-405',
        });
        expect(chatTargetOf({ chat: { space_id: 4, thread: 'kein' } }, null, [])).toEqual({
            spaceId: 4,
            thread: null,
            artifact: null,
        });
        expect(chatTargetOf({ chat: { space_id: 4 } }, null, [])).toEqual({
            spaceId: 4,
            thread: null,
            artifact: null,
        });
        expect(chatTargetOf({ chat: { space_id: 0 }, space: { id: 5 } }, null, [])).toEqual({
            spaceId: 5,
            thread: null,
            artifact: null,
        });
        expect(chatTargetOf({ chat: { space_id: 1.5 }, space: { id: 5 } }, null, [])).toEqual({
            spaceId: 5,
            thread: null,
            artifact: null,
        });
        expect(chatTargetOf({ space: { id: 5 } }, '9', [9])).toEqual({
            spaceId: 5,
            thread: null,
            artifact: null,
        });
    });

    it('elsewhere takes the stored space while visible, else the first visible one', () => {
        expect(chatTargetOf({}, '9', [3, 9])).toEqual({
            spaceId: 9,
            thread: null,
            artifact: null,
        });
        expect(chatTargetOf({}, '8', [3, 9])).toEqual({
            spaceId: 3,
            thread: null,
            artifact: null,
        });
        expect(chatTargetOf({}, '09', [3, 9])).toEqual({
            spaceId: 3,
            thread: null,
            artifact: null,
        });
        expect(chatTargetOf({}, 'x', [3])).toEqual({
            spaceId: 3,
            thread: null,
            artifact: null,
        });
        expect(chatTargetOf({}, null, [3])).toEqual({
            spaceId: 3,
            thread: null,
            artifact: null,
        });
        expect(chatTargetOf({ space: { id: -1 } }, null, [])).toBeNull();
        expect(chatTargetOf({}, '9', [])).toBeNull();
    });

    it('stores the chosen space', () => {
        const store = memoryStore();
        expect(storedChatSpace(store)).toBeNull();
        storeChatSpace(store, 12);
        expect(storedChatSpace(store)).toBe('12');
        expect(store.getItem(CHAT_SPACE_KEY)).toBe('12');
    });
});
