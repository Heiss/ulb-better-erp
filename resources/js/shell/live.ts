// Live delivery of broadcasts (CHT-01, #277): Echo over the Pusher protocol to the live server.
// Without the shared key (BROADCAST_CONNECTION=log, local and CI) nothing connects and the chat
// reloads on a timer.
import { usePage } from '@inertiajs/react';
import { configureEcho, useEcho } from '@laravel/echo-react';

import { echoOptions, liveKeyOf } from './liveConfig';

let configuredKey: string | null = null;

/** Whether live delivery is on for this page; configures Echo once, before the first channel. */
export function useLiveEnabled(): boolean {
    const key = liveKeyOf(usePage().props);
    if (key === null) return false;
    if (configuredKey !== key) {
        configureEcho(echoOptions(key, window.location));
        configuredKey = key;
    }
    return true;
}

/** Subscribes to a private channel while mounted; render it only when `useLiveEnabled()`. */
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
