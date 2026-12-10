// How the browser reaches the live server (#277): the server shares only its public key as the
// prop `live`; the WebSocket goes to the page's own origin, where the proxy hands `/app/…` to the
// live server. So one build serves every installation, with or without TLS.

/** The live server's public key from the shared prop `live`, or null: then nothing connects. */
export function liveKeyOf(props: Record<string, unknown>): string | null {
    const key = (props.live as { key?: unknown } | null | undefined)?.key;
    return typeof key === 'string' && /^[A-Za-z0-9_-]{1,200}$/.test(key) ? key : null;
}

interface Origin {
    protocol: string;
    hostname: string;
    port: string;
}

/** Echo's options for the Pusher protocol on the page's origin. */
export function echoOptions(key: string, origin: Origin) {
    const tls = origin.protocol === 'https:';
    const port = Number(origin.port) || (tls ? 443 : 80);
    return {
        broadcaster: 'reverb' as const,
        key,
        wsHost: origin.hostname,
        wsPort: port,
        wssPort: port,
        forceTLS: tls,
        enabledTransports: [tls ? ('wss' as const) : ('ws' as const)],
        namespace: false as const,
    };
}
