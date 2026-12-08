// Artifact IDs in text (issue 11, okf/architecture/references.md). Same rule as
// `ulb_core::reference::scan`; both run crates/core/src/reference_cases.json.

/** A run of characters that glue to an ID: letters, digits, `-` and `_` (Rust `char::is_alphanumeric`). */
const WORD = /[\p{Alphabetic}\p{N}_-]+/gu;
const ID = /^[A-Z][A-Z0-9]{1,5}-[1-9][0-9]{0,14}$/;

/** A piece of text: plain, or an ID such as `WI-405`. */
export type Segment = { text: string; id?: undefined } | { text: string; id: string };

/** Whether `word` is an ID: a prefix of 2 to 6 of A-Z and 0-9 (a letter first), a dash, a number without leading zero. */
export function isId(word: string): boolean {
    return ID.test(word);
}

/** The text split into plain pieces and IDs, in order; joining the texts gives the input back. */
export function segments(text: string): Segment[] {
    const result: Segment[] = [];
    let last = 0;
    for (const match of text.matchAll(WORD)) {
        const word = match[0];
        if (!isId(word)) continue;
        if (match.index > last) result.push({ text: text.slice(last, match.index) });
        result.push({ text: word, id: word });
        last = match.index + word.length;
    }
    if (last < text.length) result.push({ text: text.slice(last) });
    return result;
}

/** The distinct IDs of a text, in order of first appearance. */
export function findIds(text: string): string[] {
    return [...new Set(segments(text).flatMap((segment) => (segment.id === undefined ? [] : [segment.id])))];
}
