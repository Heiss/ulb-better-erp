// The space chat's timeline in the browser (CHT-01): the server sends a page of entries, the
// broadcast adds single messages. Threads are one block at the place of their latest message, the
// same rule as `ulb_bundle_chat::rules::timeline`.

export interface ChatMessage {
    id: number;
    /** Null for a reader who may not see the persons of the space's team (RCH-02). */
    author_id: number | null;
    author: string | null;
    body: string;
    /** Artifact ID of the thread, or null in the space chat. */
    thread: string | null;
    at: string;
}

export type ChatEntry =
    | ({ kind: 'message' } & ChatMessage)
    | { kind: 'thread'; artifact: string; count: number; last: ChatMessage };

export interface Timeline {
    entries: ChatEntry[];
    more: boolean;
}

/** The id that places an entry: its message, or the thread's latest. */
export function position(entry: ChatEntry): number {
    return entry.kind === 'message' ? entry.id : entry.last.id;
}

function isMessage(value: unknown): value is ChatMessage {
    const message = (value ?? {}) as Record<string, unknown>;
    return (
        Number.isSafeInteger(message.id) &&
        (message.author_id === null || Number.isSafeInteger(message.author_id)) &&
        (message.author === null || typeof message.author === 'string') &&
        typeof message.body === 'string' &&
        (message.thread === null || typeof message.thread === 'string') &&
        typeof message.at === 'string'
    );
}

function messageOf(value: ChatMessage): ChatMessage {
    const { id, author_id, author, body, thread, at } = value;
    return { id, author_id, author, body, thread, at };
}

/** A message from a broadcast payload, or null when it does not have the shape. */
export function parseMessage(value: unknown): ChatMessage | null {
    return isMessage(value) ? messageOf(value) : null;
}

/** The timeline from the server's answer; entries of the wrong shape are left out. */
export function parseTimeline(value: unknown): Timeline {
    const raw = (value ?? {}) as { entries?: unknown; more?: unknown };
    const entries = Array.isArray(raw.entries)
        ? raw.entries.flatMap((entry: unknown): ChatEntry[] => {
              const item = (entry ?? {}) as Record<string, unknown>;
              if (item.kind === 'message' && isMessage(item)) return [{ kind: 'message', ...messageOf(item) }];
              if (
                  item.kind === 'thread' &&
                  typeof item.artifact === 'string' &&
                  Number.isSafeInteger(item.count) &&
                  (item.count as number) > 0 &&
                  isMessage(item.last)
              ) {
                  return [
                      {
                          kind: 'thread',
                          artifact: item.artifact,
                          count: item.count as number,
                          last: messageOf(item.last),
                      },
                  ];
              }
              return [];
          })
        : [];
    return { entries, more: raw.more === true };
}

/**
 * Adds a message that arrived live. A message already shown changes nothing (the sender sees
 * their own message from the answer and from the broadcast). A thread message moves its block to
 * the end with one more message; a message of a thread not on the page starts a new block.
 */
export function addMessage(timeline: Timeline, message: ChatMessage): Timeline {
    const known = timeline.entries.some((entry) =>
        entry.kind === 'message'
            ? entry.id === message.id
            : entry.last.id >= message.id && entry.artifact === message.thread,
    );
    if (known) return timeline;
    let entry: ChatEntry = { kind: 'message', ...message };
    let entries = timeline.entries;
    if (message.thread !== null) {
        const block = entries.find((item) => item.kind === 'thread' && item.artifact === message.thread);
        entry = {
            kind: 'thread',
            artifact: message.thread,
            count: block?.kind === 'thread' ? block.count + 1 : 1,
            last: message,
        };
        entries = entries.filter((item) => item !== block);
    }
    const next = [...entries, entry].sort((a, b) => position(a) - position(b));
    return { ...timeline, entries: next };
}

/** Puts an older page in front: entries already shown win, `more` comes from the older page. */
export function addOlder(timeline: Timeline, older: Timeline): Timeline {
    const shown = new Set(
        timeline.entries.map((entry) => (entry.kind === 'message' ? `m${entry.id}` : `t${entry.artifact}`)),
    );
    const fresh = older.entries.filter(
        (entry) => !shown.has(entry.kind === 'message' ? `m${entry.id}` : `t${entry.artifact}`),
    );
    return { entries: [...fresh, ...timeline.entries], more: older.more };
}

/**
 * The newest page loaded again (reload without live delivery): it replaces the newest entries,
 * older pages loaded before stay in front of it.
 */
export function refresh(current: Timeline | null, newest: Timeline): Timeline {
    if (current === null || newest.entries.length === 0) return newest;
    const first = position(newest.entries[0]);
    const kept = addOlder(newest, {
        entries: current.entries.filter((entry) => position(entry) < first),
        more: current.more,
    });
    return kept.entries.length === newest.entries.length ? newest : kept;
}
