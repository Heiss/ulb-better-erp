import { describe, expect, it } from 'vitest';

import { type ActionSpec, UiRegistry, checkId } from './registry';

const action = (id: string, disabledReason: string | null = null): ActionSpec => ({
    id,
    label: 'Speichern',
    kind: 'button',
    disabledReason,
});

describe('UI registry', () => {
    it('accepts area.name and area.name:key IDs only', () => {
        for (const ok of ['shell.logout', 'references.unlink:WI-12', 'spaces.slot:board', 'a.b.c']) {
            expect(() => checkId(ok)).not.toThrow();
        }
        for (const bad of ['logout', 'Shell.logout', 'shell.', 'shell.log out', '.x', 'shell.x:', 'shell.x:a b']) {
            expect(() => checkId(bad)).toThrow(/area\.name/);
        }
    });

    it('refuses a disabled action without a reason and an action without a label', () => {
        const registry = new UiRegistry();
        expect(() => registry.actions.register(action('a.b', ' '), () => null)).toThrow(/without a reason/);
        expect(() => registry.actions.register({ ...action('a.b'), label: '' }, () => null)).toThrow(/no label/);
    });

    it('numbers repeated IDs in mount order and frees them on dispose', () => {
        const registry = new UiRegistry();
        const first = registry.actions.register(action('references.badge:WI-1'), () => null);
        const second = registry.actions.register(action('references.badge:WI-1'), () => null);
        const third = registry.actions.register(action('references.badge:WI-1'), () => null);
        expect([first.id, second.id, third.id]).toEqual([
            'references.badge:WI-1',
            'references.badge:WI-1~2',
            'references.badge:WI-1~3',
        ]);
        second.dispose();
        expect(registry.actions.list().map((entry) => entry.spec.id)).toEqual([
            'references.badge:WI-1',
            'references.badge:WI-1~3',
        ]);
        expect(registry.actions.register(action('references.badge:WI-1'), () => null).id).toBe(
            'references.badge:WI-1~2',
        );
    });

    it('keeps the assigned ID on update and checks the new state', () => {
        const registry = new UiRegistry();
        registry.actions.register(action('login.submit'), () => null);
        const second = registry.actions.register(action('login.submit'), () => null);
        second.update(action('login.submit', 'Wird gesendet …'));
        expect(registry.actions.find('login.submit~2')?.spec).toEqual({
            ...action('login.submit~2', 'Wird gesendet …'),
        });
        expect(() => second.update(action('login.submit', ''))).toThrow(/without a reason/);
    });

    it('does not let a stale registration remove a newer one', () => {
        const registry = new UiRegistry();
        const old = registry.actions.register(action('shell.logout'), () => null);
        old.dispose();
        registry.actions.register(action('shell.logout'), () => null);
        old.dispose();
        expect(registry.actions.find('shell.logout')).toBeDefined();
    });

    it('validates fields like actions', () => {
        const registry = new UiRegistry();
        expect(() =>
            registry.fields.register(
                { id: 'q', label: 'Suche', type: 'search', required: false, error: null },
                () => null,
            ),
        ).toThrow(/area\.name/);
        const field = registry.fields.register(
            { id: 'shell.search', label: 'Suche', type: 'search', required: false, error: null },
            () => null,
        );
        expect(field.id).toBe('shell.search');
    });
});
