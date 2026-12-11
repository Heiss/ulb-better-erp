import { readdirSync, readFileSync } from 'node:fs';
import path from 'node:path';
import { describe, expect, it } from 'vitest';

import { afterSend } from './sent';

function files(dir: string): string[] {
    return readdirSync(dir, { withFileTypes: true }).flatMap((entry) =>
        entry.isDirectory() ? files(path.join(dir, entry.name)) : [path.join(dir, entry.name)],
    );
}

describe('afterSend', () => {
    it('empties the field only when it still holds the sent text', () => {
        expect(afterSend('Hallo', 'Hallo')).toBe('');
        expect(afterSend('Notiz', 'Hallo')).toBe('Notiz');
        expect(afterSend('', 'Hallo')).toBe('');
    });

    it('is used wherever a field is cleared after an awaited send', () => {
        // A literal `setX('')` within a few lines after `await` or `.then(` clears what was typed meanwhile.
        const offenders = files('resources/js')
            .filter((file) => file.endsWith('.tsx'))
            .flatMap((file) => {
                const lines = readFileSync(file, 'utf8').split('\n');
                return lines
                    .map((line, index) => ({ line, index }))
                    .filter(({ line }) => /\bset[A-Z]\w*\(''\)/.test(line))
                    .filter(({ index }) =>
                        lines.slice(Math.max(0, index - 12), index).some((before) => /\bawait\b|\.then\(/.test(before)),
                    )
                    .map(({ index }) => `${file}:${index + 1}`);
            });
        expect(offenders).toEqual([]);
    });
});
