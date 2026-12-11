// The chat column is always visible and only collapses to a strip (CHT-02, WI-02).
import { isId } from '../references/ids';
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

export const CHAT_SPACE_KEY = 'ulb.chat.space';

/** What the chat column shows: the chat of a space, or the thread of one artifact in it (CHT-01). */
export interface ChatTarget {
    spaceId: number;
    /** Artifact ID such as `WI-405`, or null for the space chat. */
    thread: string | null;
    /** The artifact the page shows (CHT-04), or null: the column can switch to it and prefills it. */
    artifact: string | null;
}

function idOf(value: unknown): number | null {
    return Number.isSafeInteger(value) && (value as number) > 0 ? (value as number) : null;
}

/**
 * The chat the column shows. A page names it in the shared prop `chat` (`space_id`, optional
 * `thread`); a space page shows its own space; elsewhere the space chosen last, if the user still
 * sees it, else the first space the user sees. Null when the user sees no space.
 */
export function chatTargetOf(
    props: Record<string, unknown>,
    stored: string | null,
    visible: number[],
): ChatTarget | null {
    const chat = (props.chat ?? {}) as { space_id?: unknown; thread?: unknown };
    const named = idOf(chat.space_id);
    if (named !== null) {
        const thread = typeof chat.thread === 'string' && isId(chat.thread) ? chat.thread : null;
        return { spaceId: named, thread, artifact: thread };
    }
    const page = idOf(((props.space ?? {}) as { id?: unknown }).id);
    if (page !== null) return { spaceId: page, thread: null, artifact: null };
    const chosen = stored !== null && /^[1-9][0-9]*$/.test(stored) ? Number(stored) : null;
    if (chosen !== null && visible.includes(chosen)) return { spaceId: chosen, thread: null, artifact: null };
    return visible.length > 0 ? { spaceId: visible[0], thread: null, artifact: null } : null;
}

export function storedChatSpace(store: Store | undefined): string | null {
    return readStored(store, CHAT_SPACE_KEY);
}

export function storeChatSpace(store: Store | undefined, spaceId: number): void {
    writeStored(store, CHAT_SPACE_KEY, String(spaceId));
}
