// Where the driver may go (okf/ai-control/ui-bridge.md, safety): a loopback app only, and only
// paths of that app. Pure functions, unit-tested in tests/driver-target.spec.ts.

const LOOPBACK = new Set(['127.0.0.1', 'localhost', '[::1]', '::1']);

/** The base URL of the app under test; refuses anything but a loopback http(s) origin. */
export function checkBaseUrl(raw: string): URL {
    const url = new URL(raw);
    if (url.protocol !== 'http:' && url.protocol !== 'https:') throw new Error(`base URL ${raw}: http or https only`);
    if (!LOOPBACK.has(url.hostname)) {
        throw new Error(`base URL ${raw}: the driver only drives a test environment on this machine (loopback)`);
    }
    return new URL(url.origin);
}

/** A path of the app (`/search?q=x`); refuses other origins, protocol-relative and script URLs. */
export function resolvePath(base: URL, path: string): string {
    if (!path.startsWith('/') || path.startsWith('//') || /[\\\s]/.test(path.slice(0, 2))) {
        throw new Error(`"${path}" is not a path of the app; give one starting with a single "/"`);
    }
    const url = new URL(path, base);
    if (url.origin !== base.origin) throw new Error(`"${path}" leaves the app`);
    return url.href;
}
