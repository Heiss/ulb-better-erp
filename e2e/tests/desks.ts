// A ticket desk is a singleton of its space, and the spec files run in parallel on two workers. When
// tickets.spec.ts named the desk of the shared space "IT-Service" and tickets-routing.spec.ts renamed it
// "Service Team 1.1.1" at the same time, the save message the first one waited for never came (merge
// queue of PR 308). Every spec takes the name of a desk from here, so all writes to one desk agree;
// desks.spec.ts checks that.

/** The seeded space that several spec files act in as its team. */
export const OWN_SPACE = 'Raum Team 1.1.1';

/** The one name the desk of `space` gets from every spec. */
export function deskName(space: string): string {
    return space === OWN_SPACE ? 'IT-Service' : space.replace('Raum ', 'Service ');
}
