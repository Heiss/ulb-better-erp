import { describe, expect, it } from 'vitest';

import { memoryStore } from './storage';

import { CHAT_KEY, NARROW_WIDTH, chatOpen, storeChatOpen } from './chat';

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
