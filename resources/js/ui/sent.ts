/**
 * The text of a field once what was sent from it has arrived: empty when the field still holds exactly the sent
 * text, else what the person typed meanwhile. A form that clears its field after an awaited send uses this with
 * a state updater (`setText((current) => afterSend(current, sent))`), so typing during the send is never lost
 * (found in the ticket page: a note typed while the answer was sending was wiped, `sent.test.ts`).
 */
export function afterSend(current: string, sent: string): string {
    return current === sent ? '' : current;
}
