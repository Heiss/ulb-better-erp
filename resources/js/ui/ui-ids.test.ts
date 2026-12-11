import { readFileSync, readdirSync, statSync } from 'node:fs';
import { join, relative } from 'node:path';
import { describe, expect, it } from 'vitest';

import { checkId } from './registry';

// A UI ID built from a template literal is only checked when the component renders: `checkId` throws
// and the whole page goes blank. Found in #31: `chat.suggest:${thread}:${key}` had a second colon and
// broke the chat column as soon as a suggestion appeared. This test builds every template ID with a
// sample value in each slot (an artifact ID, as most keys are), so a broken shape fails before render.

const JS = join(__dirname, '..');

function sources(dir: string): string[] {
    return readdirSync(dir).flatMap((name) => {
        const path = join(dir, name);
        if (statSync(path).isDirectory()) return sources(path);
        return name.endsWith('.tsx') ? [path] : [];
    });
}

/** Every `uiId={`...`}` template of the source, with each `${...}` slot filled by `WI-4`. */
function templateIds(source: string): string[] {
    return [...source.matchAll(/uiId=\{`([^`]*)`\}/g)].map((match) => match[1].replace(/\$\{[^}]*\}/g, 'WI-4'));
}

describe('UI IDs built from templates', () => {
    it('fills the slots of a template', () => {
        expect(templateIds('<A uiId={`chat.view:${thread}`} /> <B uiId="x.y" />')).toEqual(['chat.view:WI-4']);
    });

    it('keep the naming rule of the UI bridge for any value in their slots', () => {
        const broken = sources(JS).flatMap((path) =>
            templateIds(readFileSync(path, 'utf8')).flatMap((id) => {
                try {
                    checkId(id);
                    return [];
                } catch {
                    return [`${relative(JS, path)}: ${id}`];
                }
            }),
        );
        expect(broken).toEqual([]);
    });
});
