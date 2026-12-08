import { describe, expect, it } from 'vitest';

import { type BadgeInfo, BadgeStore, MAX_PER_REQUEST } from './badges';

function badge(id: string): BadgeInfo {
    return { id, kind: 'Test', title: `Titel ${id}`, summary: '', url: `/x/${id}`, class: 'V2' };
}

/** A fetcher that sees only the IDs in `visible` and records every request. */
function server(visible: string[]) {
    const requests: string[][] = [];
    const fetcher = (ids: string[]) => {
        requests.push(ids);
        return Promise.resolve(ids.filter((id) => visible.includes(id)).map(badge));
    };
    return { requests, fetcher };
}

describe('badge store', () => {
    it('keeps visible badges and records the IDs the server left out', async () => {
        const { requests, fetcher } = server(['WI-1']);
        const store = new BadgeStore(fetcher);
        expect(store.get('WI-1')).toBeUndefined();
        await store.load(['WI-1', 'WI-2', 'WI-1']);
        expect(requests).toEqual([['WI-1', 'WI-2']]);
        expect(store.get('WI-1')).toEqual(badge('WI-1'));
        expect(store.get('WI-2')).toBeNull();
    });

    it('asks for each ID only once, also while a request runs', async () => {
        const { requests, fetcher } = server(['WI-1', 'WI-2']);
        const store = new BadgeStore(fetcher);
        await Promise.all([store.load(['WI-1']), store.load(['WI-1', 'WI-2'])]);
        await store.load(['WI-1', 'WI-2']);
        expect(requests).toEqual([['WI-1'], ['WI-2']]);
    });

    it('splits requests at the server limit', async () => {
        const ids = Array.from({ length: MAX_PER_REQUEST * 2 + 1 }, (_, index) => `WI-${index + 1}`);
        const { requests, fetcher } = server([]);
        await new BadgeStore(fetcher).load(ids);
        expect(requests.map((request) => request.length)).toEqual([MAX_PER_REQUEST, MAX_PER_REQUEST, 1]);
        expect(MAX_PER_REQUEST).toBe(50);
    });

    it('needs no request for seeded badges', async () => {
        const { requests, fetcher } = server(['WI-1']);
        const store = new BadgeStore(fetcher);
        store.seed([badge('WI-1')]);
        await store.load(['WI-1']);
        expect(requests).toEqual([]);
        expect(store.get('WI-1')?.title).toBe('Titel WI-1');
    });

    it('leaves IDs unknown after a failed request, so a later load asks again', async () => {
        let fail = true;
        const requests: string[][] = [];
        const store = new BadgeStore((ids) => {
            requests.push(ids);
            return fail ? Promise.reject(new Error('offline')) : Promise.resolve(ids.map(badge));
        });
        await store.load(['WI-1']);
        expect(store.get('WI-1')).toBeUndefined();
        fail = false;
        await store.load(['WI-1']);
        expect(store.get('WI-1')).toEqual(badge('WI-1'));
        expect(requests).toEqual([['WI-1'], ['WI-1']]);
    });
});
