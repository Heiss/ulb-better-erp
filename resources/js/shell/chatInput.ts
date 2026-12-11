// What the chat's input understands (CHT-04, CHT-05): `/` actions, `#` references and `@` mentions while
// typing, the reference of the shown artifact prefilled, and the mentions a message sends. Pure functions,
// so every rule is a unit test; ChatPanel only wires them.
import { isId } from '../references/ids';
import { readStored, writeStored, type Store } from './storage';

/** An action typed as `/name` (CHT-05). */
export type SlashCommand =
    | { kind: 'space' }
    | { kind: 'thread'; artifact: string | null }
    | { kind: 'help' }
    | { kind: 'unknown'; name: string };

/** The actions, as the help lists them. */
export const SLASH_COMMANDS = ['/raum', '/thread', '/thread WI-4', '/hilfe'] as const;

/**
 * The action a text asks for, or null for a plain message. `/raum` opens the space chat, `/thread`
 * the thread of the shown artifact (a new chat on it), `/thread WI-4` that artifact's thread, `/hilfe`
 * lists the actions; any other `/word` is unknown. A text with a second line is always a message.
 */
export function parseSlash(text: string): SlashCommand | null {
    const trimmed = text.trim();
    if (!trimmed.startsWith('/') || trimmed.includes('\n')) return null;
    const [name, ...rest] = trimmed.slice(1).split(/\s+/);
    const lower = name.toLowerCase();
    if (lower === 'raum' || lower === 'space') return rest.length === 0 ? { kind: 'space' } : { kind: 'unknown', name };
    if (lower === 'thread') {
        if (rest.length === 0) return { kind: 'thread', artifact: null };
        const artifact = rest[0].replace(/^#/, '').toUpperCase();
        return rest.length === 1 && isId(artifact) ? { kind: 'thread', artifact } : { kind: 'unknown', name };
    }
    if (lower === 'hilfe' || lower === 'help') return { kind: 'help' };
    return { kind: 'unknown', name };
}

/** A `#` or `@` being typed: its trigger, the text after it up to the caret, and where it starts. */
export interface Token {
    trigger: '#' | '@';
    query: string;
    start: number;
}

/** Longest `@` query: a first and a last name. */
const MAX_NAME_QUERY = 40;

/**
 * The `#` or `@` token that ends at the caret, or null. It starts at the text's start or after white
 * space. A `#` query has no space; an `@` query may hold spaces (names such as "Grace Hopper") but no
 * line break and at most 40 characters.
 */
export function tokenAt(text: string, caret: number): Token | null {
    const before = text.slice(0, caret);
    for (let start = before.length - 1; start >= 0 && before.length - start <= MAX_NAME_QUERY + 1; start -= 1) {
        const char = before[start];
        if (char === '\n') return null;
        if ((char === '#' || char === '@') && (start === 0 || /\s/.test(before[start - 1]))) {
            const query = before.slice(start + 1);
            if (char === '#' && /\s/.test(query)) return null;
            return { trigger: char, query, start };
        }
    }
    return null;
}

/** The candidates whose text starts with the query, or holds it after a space; case ignored; at most 8. */
export function matching(query: string, candidates: string[]): string[] {
    const wanted = query.toLowerCase();
    return candidates
        .filter((candidate) => {
            const lower = candidate.toLowerCase();
            return lower.startsWith(wanted) || lower.includes(` ${wanted}`);
        })
        .slice(0, 8);
}

/** The text with the token replaced by `replacement` and a space, and the caret after it. */
export function replaceToken(
    text: string,
    token: Token,
    caret: number,
    replacement: string,
): { text: string; caret: number } {
    const inserted = `${replacement} `;
    const after = text.slice(caret).replace(/^ /, '');
    return {
        text: text.slice(0, token.start) + inserted + after,
        caret: token.start + inserted.length,
    };
}

/** A person one may mention, as `chat.members` names them. */
export interface Person {
    id: number;
    name: string;
}

/** The ids of the chosen persons whose `@Name` is still in the text, each once. */
export function mentionedIds(text: string, chosen: Person[]): number[] {
    const ids: number[] = [];
    for (const person of chosen) {
        if (text.includes(`@${person.name}`) && !ids.includes(person.id)) ids.push(person.id);
    }
    return ids;
}

/** The persons from `chat.members`; entries of the wrong shape are left out. */
export function parsePeople(value: unknown): Person[] {
    if (!Array.isArray(value)) return [];
    return value.flatMap((item: unknown) => {
        const raw = (item ?? {}) as { id?: unknown; name?: unknown };
        return Number.isSafeInteger(raw.id) && typeof raw.name === 'string' && raw.name !== ''
            ? [{ id: raw.id as number, name: raw.name }]
            : [];
    });
}

export const PREFILL_KEY = 'ulb.chat.prefill';

/** Whether the shown artifact's reference is prefilled in the space chat's input (CHT-04): on unless switched off. */
export function prefillOn(store: Store | undefined): boolean {
    return readStored(store, PREFILL_KEY) !== 'off';
}

export function storePrefill(store: Store | undefined, on: boolean): void {
    writeStored(store, PREFILL_KEY, on ? 'on' : 'off');
}

/** The input's starting text: the shown artifact's ID and a space when prefilling is on, else empty. */
export function prefillText(artifact: string | null, on: boolean): string {
    return artifact !== null && on ? `${artifact} ` : '';
}
