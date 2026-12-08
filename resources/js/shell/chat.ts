// The chat column is always visible and only collapses to a strip (CHT-02, WI-02).
export const CHAT_KEY = 'ulb.chat';

/** Below this width the chat starts collapsed, so the work area keeps room. */
export const NARROW_WIDTH = 768;

type Store = Pick<Storage, 'getItem' | 'setItem'>;

export function chatOpen(store: Store | undefined, width: number): boolean {
    let stored: string | null = null;
    try {
        stored = store?.getItem(CHAT_KEY) ?? null;
    } catch {
        stored = null;
    }
    if (stored === 'open') return true;
    if (stored === 'closed') return false;
    return width >= NARROW_WIDTH;
}

export function storeChatOpen(store: Store | undefined, open: boolean): void {
    try {
        store?.setItem(CHAT_KEY, open ? 'open' : 'closed');
    } catch {
        // Storage may be blocked; the column still collapses for this page.
    }
}
