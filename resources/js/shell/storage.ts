// Browser storage that may be missing or blocked; a failure falls back to the default.
export type Store = Pick<Storage, 'getItem' | 'setItem'>;

export function readStored(store: Store | undefined, key: string): string | null {
    try {
        return store?.getItem(key) ?? null;
    } catch {
        return null;
    }
}

export function writeStored(store: Store | undefined, key: string, value: string): void {
    try {
        store?.setItem(key, value);
    } catch {
        // Blocked storage: the choice holds for this page only.
    }
}

/** In-memory store for tests. */
export function memoryStore(initial: Record<string, string> = {}): Store {
    const data = new Map(Object.entries(initial));
    return { getItem: (k) => data.get(k) ?? null, setItem: (k, v) => void data.set(k, v) };
}
