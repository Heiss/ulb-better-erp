/**
 * DS-FRM-05: after a send, a text field is emptied only while it still holds the text that was sent.
 * Text typed while the request ran stays (#332: a note typed during a slow answer was wiped, so the
 * required field blocked its own save). Use as `setText(clearSent(sent))`.
 */
export function clearSent(sent: string): (current: string) => string {
    return (current) => (current === sent ? '' : current);
}
