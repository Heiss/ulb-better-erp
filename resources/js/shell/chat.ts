// The chat column is always visible and only collapses to a strip (CHT-02, WI-02).
import { readStored, writeStored, type Store } from './storage';

export const CHAT_KEY = 'ulb.chat';

/** Below this width the chat starts collapsed, so the work area keeps room. */
export const NARROW_WIDTH = 768;

export function chatOpen(store: Store | undefined, width: number): boolean {
    const stored = readStored(store, CHAT_KEY);
    if (stored === 'open') return true;
    if (stored === 'closed') return false;
    return width >= NARROW_WIDTH;
}

export function storeChatOpen(store: Store | undefined, open: boolean): void {
    writeStored(store, CHAT_KEY, open ? 'open' : 'closed');
}
