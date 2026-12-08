// Zone band slot: the shielded V3 zone shows a permanent coloured "V3" band (okf/architecture/zones.md, Z1).
export type Zone = 'n' | 'v3';

/** The zone from the shared page props; anything unknown is the normal zone. */
export function zoneOf(props: Record<string, unknown>): Zone {
    return typeof props.zone === 'string' && props.zone.toLowerCase() === 'v3' ? 'v3' : 'n';
}

/** The configured application name from the shared page props, or nothing. */
export function appName(props: Record<string, unknown>): string {
    return typeof props.name === 'string' ? props.name : '';
}
