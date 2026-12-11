import { describe, expect, it } from 'vitest';

import { assignmentPath, holderText, pullPath, routePath, routingPath, type Routing } from './routing';

const labels = {
    free: 'frei',
    mine: 'Ihnen',
    hidden: 'vergeben',
    to: (name: string) => `an ${name}`,
};

function routing(change: Partial<Routing>): Routing {
    return {
        assigned: false,
        mine: false,
        assignee: null,
        may_take: false,
        may_release: false,
        may_route: false,
        targets: [],
        suggestions: [],
        ...change,
    };
}

describe('ticket distribution', () => {
    it('builds the command paths', () => {
        expect(routingPath(3)).toBe('/api/tickets/3/routing');
        expect(assignmentPath(3)).toBe('/api/tickets/3/assignment');
        expect(routePath(3)).toBe('/api/tickets/3/route');
        expect(pullPath(7)).toBe('/api/spaces/7/tickets/pull');
    });

    it('says who holds a ticket without naming a hidden person', () => {
        expect(holderText(routing({}), labels)).toBe('frei');
        expect(holderText(routing({ assigned: true, mine: true }), labels)).toBe('Ihnen');
        expect(holderText(routing({ assigned: true, assignee: { id: 2, name: 'Ada' } }), labels)).toBe('an Ada');
        expect(holderText(routing({ assigned: true }), labels)).toBe('vergeben');
        expect(holderText(routing({ assigned: true, assignee: { id: 2, name: null } }), labels)).toBe('vergeben');
    });
});
