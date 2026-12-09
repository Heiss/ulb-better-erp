// The dot on "Änderungen" until the newest version was seen on this device (CHG-05).
import { type Store, readStored, writeStored } from './storage';

export const CHANGELOG_SEEN_KEY = 'ulb.changelog.seen';
export const CHANGELOG_PATH = '/aenderungen';

/** Key of the newest changelog version from the shared prop `changelogNewest`, or nothing. */
export function newestOf(props: Record<string, unknown>): string | null {
    const newest = props.changelogNewest;
    return typeof newest === 'string' && newest !== '' ? newest : null;
}

/** True when there is a newest version that this device has not seen yet. */
export function unseen(store: Store | undefined, newest: string | null): boolean {
    return newest !== null && readStored(store, CHANGELOG_SEEN_KEY) !== newest;
}

/** Stores the newest version as seen on this device. */
export function markSeen(store: Store | undefined, newest: string | null): void {
    if (newest !== null) writeStored(store, CHANGELOG_SEEN_KEY, newest);
}

/** `YYYY-MM-DD` as `DD.MM.YYYY`; anything else unchanged. */
export function germanDate(date: string): string {
    const match = /^(\d{4})-(\d{2})-(\d{2})$/.exec(date);
    return match ? `${match[3]}.${match[2]}.${match[1]}` : date;
}
