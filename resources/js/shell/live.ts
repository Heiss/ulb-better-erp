// Live delivery of broadcasts (CHT-01): Echo over the Pusher protocol to Reverb. Without a Reverb
// key (BROADCAST_CONNECTION=log, local and CI) nothing connects and the chat reloads on a timer.
import { configureEcho, useEcho } from '@laravel/echo-react';

export const liveEnabled = Boolean(import.meta.env.VITE_REVERB_APP_KEY);

/** Once, before the first render. */
export function configureLive(): void {
    if (liveEnabled) configureEcho({ broadcaster: 'reverb', namespace: false });
}

/** Subscribes to a private channel while mounted; render it only when `liveEnabled`. */
export function LiveChannel({
    channel,
    event,
    onEvent,
}: {
    channel: string;
    event: string;
    onEvent: (payload: unknown) => void;
}) {
    useEcho(channel, event, onEvent, [channel]);
    return null;
}
