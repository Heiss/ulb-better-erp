// Distribution of tickets (#52, TKT-10) over REST: the same commands MCP offers.

export { command as call } from '../http/command';

export function routingPath(ticketId: number): string {
    return `/api/tickets/${ticketId}/routing`;
}

export function assignmentPath(ticketId: number): string {
    return `/api/tickets/${ticketId}/assignment`;
}

export function routePath(ticketId: number): string {
    return `/api/tickets/${ticketId}/route`;
}

export function pullPath(spaceId: number): string {
    return `/api/spaces/${spaceId}/tickets/pull`;
}

export interface Target {
    space_id: number;
    name: string;
}

export interface RoutingSuggestion {
    source: string;
    space_id: number | null;
    space: string | null;
    assignee_id: number | null;
    assignee: string | null;
    reason: string;
}

/** What `tickets.routing.show` answers. */
export interface Routing {
    assigned: boolean;
    mine: boolean;
    assignee: { id: number; name: string | null } | null;
    may_take: boolean;
    may_release: boolean;
    may_route: boolean;
    targets: Target[];
    suggestions: RoutingSuggestion[];
}

/** The line that says who holds the ticket, without naming whom the reader may not see. */
export function holderText(
    routing: Routing,
    labels: { free: string; mine: string; hidden: string; to: (name: string) => string },
): string {
    if (!routing.assigned) return labels.free;
    if (routing.mine) return labels.mine;
    if (routing.assignee?.name) return labels.to(routing.assignee.name);
    return labels.hidden;
}
