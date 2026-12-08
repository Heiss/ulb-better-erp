// Typed readers for the shared Inertia page props the shell uses.
export type Zone = 'n' | 'v3';

type Props = Record<string, unknown>;

/** Zone band slot: V3 shows a permanent coloured band (okf/architecture/zones.md, Z1). Unknown is zone N. */
export function zoneOf(props: Props): Zone {
    return typeof props.zone === 'string' && props.zone.toLowerCase() === 'v3' ? 'v3' : 'n';
}

/** Name of the signed-in user from `auth.user` (contract with issue 8), or nothing. */
export function userName(props: Props): string | null {
    const auth = props.auth as { user?: { name?: unknown } | null } | undefined;
    const name = auth?.user?.name;
    return typeof name === 'string' && name !== '' ? name : null;
}

export interface SpaceEntry {
    id: number;
    name: string;
    href: string;
}

/** The spaces the user sees, from the shared prop `spaces` (issue 10), as navigation entries. */
export function spacesOf(props: Props): SpaceEntry[] {
    if (!Array.isArray(props.spaces)) return [];
    return props.spaces.flatMap((space: unknown) => {
        const { id, name } = (space ?? {}) as { id?: unknown; name?: unknown };
        return Number.isSafeInteger(id) && typeof name === 'string' && name !== ''
            ? [{ id: id as number, name, href: `/spaces/${id as number}` }]
            : [];
    });
}
