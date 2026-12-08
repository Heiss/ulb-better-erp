// Badges of artifact IDs (issue 11): loaded from `GET /api/references`, at most
// 50 IDs per request, each ID asked once per page. The server answers only
// for artifacts the reader may see; an ID it leaves out stays plain text.

/** Short info of one artifact, as `references.resolve` returns it. */
export interface BadgeInfo {
    id: string;
    kind: string;
    title: string;
    summary: string;
    url: string;
    class: string;
}

/** Loads the badges of at most 50 IDs; returns only the visible ones. */
export type Fetcher = (ids: string[]) => Promise<BadgeInfo[]>;

/** Most IDs per request (`ulb_core::reference::MAX_RESOLVE`). */
export const MAX_PER_REQUEST = 50;

/** Known badges and misses of one page; asks the server only for IDs it has not asked yet. */
export class BadgeStore {
    private readonly known = new Map<string, BadgeInfo | null>();
    private readonly pending = new Map<string, Promise<void>>();

    constructor(private readonly fetcher: Fetcher) {}

    /** Records badges the page already has, such as those in its props. */
    seed(badges: BadgeInfo[]): void {
        for (const badge of badges) this.known.set(badge.id, badge);
    }

    /** The badge of `id`; `undefined` while unknown, `null` when the server left it out. */
    get(id: string): BadgeInfo | null | undefined {
        return this.known.get(id);
    }

    /** Loads every ID not known yet, in requests of at most 50 IDs. A failed request leaves its IDs unknown. */
    async load(ids: string[]): Promise<void> {
        const waiting: Promise<void>[] = [];
        const missing: string[] = [];
        for (const id of new Set(ids)) {
            const pending = this.pending.get(id);
            if (pending !== undefined) waiting.push(pending);
            else if (!this.known.has(id)) missing.push(id);
        }
        for (let start = 0; start < missing.length; start += MAX_PER_REQUEST) {
            const chunk = missing.slice(start, start + MAX_PER_REQUEST);
            const request = this.request(chunk);
            for (const id of chunk) this.pending.set(id, request);
            waiting.push(request);
        }
        await Promise.all(waiting);
    }

    private async request(ids: string[]): Promise<void> {
        try {
            const badges = await this.fetcher(ids);
            const found = new Map(badges.map((badge) => [badge.id, badge]));
            for (const id of ids) this.known.set(id, found.get(id) ?? null);
        } catch {
            // Unknown IDs stay plain text; the next render asks again.
        } finally {
            for (const id of ids) this.pending.delete(id);
        }
    }
}

/** The browser's fetcher: the session cookie signs the request in. */
export const fetchBadges: Fetcher = async (ids) => {
    const response = await fetch(`/api/references?ids=${encodeURIComponent(ids.join(','))}`, {
        headers: { accept: 'application/json' },
        credentials: 'same-origin',
    });
    if (!response.ok) throw new Error(`references: ${response.status}`);
    const body = (await response.json()) as { badges: BadgeInfo[] };
    return body.badges;
};

/** The store of the running page. */
export const badgeStore = new BadgeStore(fetchBadges);
