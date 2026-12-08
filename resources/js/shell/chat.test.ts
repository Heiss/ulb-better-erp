import { describe, expect, it } from 'vitest';

import { CHAT_KEY, NARROW_WIDTH, chatOpen, storeChatOpen } from './chat';

function memory(initial: Record<string, string> = {}) {
    const data = new Map(Object.entries(initial));
    return { getItem: (k: string) => data.get(k) ?? null, setItem: (k: string, v: string) => void data.set(k, v) };
}

describe('chat column', () => {
    it('starts open on wide screens and collapsed on narrow ones', () => {
        expect(chatOpen(memory(), NARROW_WIDTH)).toBe(true);
        expect(chatOpen(memory(), NARROW_WIDTH - 1)).toBe(false);
    });

    it('keeps the stored choice regardless of width', () => {
        expect(chatOpen(memory({ [CHAT_KEY]: 'closed' }), 1920)).toBe(false);
        expect(chatOpen(memory({ [CHAT_KEY]: 'open' }), 320)).toBe(true);
    });

    it('stores the choice', () => {
        const store = memory();
        storeChatOpen(store, false);
        expect(chatOpen(store, 1920)).toBe(false);
    });
});
