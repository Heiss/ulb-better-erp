import { de } from './de';

type Leaves<T, P extends string = ''> = {
    [K in keyof T & string]: T[K] extends string ? `${P}${K}` : Leaves<T[K], `${P}${K}.`>;
}[keyof T & string];

/** A key of the German text table, e.g. `shell.search`. */
export type TextKey = Leaves<typeof de>;

/** Returns the text for `key`, with `{name}` placeholders replaced from `params`. */
export function t(key: TextKey, params: Record<string, string> = {}): string {
    const text = key.split('.').reduce<unknown>((node, part) => (node as Record<string, unknown>)[part], de) as string;
    return text.replace(/\{(\w+)\}/g, (match, name: string) => params[name] ?? match);
}
