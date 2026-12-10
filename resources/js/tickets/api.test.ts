import { describe, expect, it } from 'vitest';

import { deskPath, entryPath, messageOf, storePath, textOf, xsrfToken } from './api';

describe('ticket writes', () => {
    it('reads the XSRF token from the cookie', () => {
        expect(xsrfToken('a=1; XSRF-TOKEN=abc%3D; b=2')).toBe('abc=');
        expect(xsrfToken('a=1')).toBeNull();
    });

    it('builds the command paths', () => {
        expect(storePath(3)).toBe('/api/ticket-desks/3/tickets');
        expect(deskPath(7)).toBe('/api/spaces/7/tickets/desk');
        expect(entryPath(12)).toBe('/api/tickets/12/entries');
    });

    it('reads text fields only', () => {
        const form = new FormData();
        form.set('subject', 'Drucker');
        expect(textOf(form, 'subject')).toBe('Drucker');
        expect(textOf(form, 'missing')).toBe('');
    });

    it('shows the server message of a refusal, else the status', () => {
        expect(messageOf(422, { message: 'Der Betreff ist leer.' })).toBe('Der Betreff ist leer.');
        expect(messageOf(404, { message: '' })).toBe('HTTP 404');
        expect(messageOf(500, null)).toBe('HTTP 500');
    });
});
