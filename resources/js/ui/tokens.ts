/**
 * Design tokens of the web client (okf/design/tokens.md). Colours are Tailwind's default scales;
 * a page may use only the families named here, by role. `design-rules.test.ts` enforces it.
 */
export const colourRoles = {
    /** Surfaces, text, borders, hover backgrounds. */
    neutral: 'zinc',
    /** Primary actions, badges, the switch when on, the progress bar. */
    accent: 'sky',
    /** Validation messages, the V3 band. */
    danger: 'red',
    /** Status notes (`role="status"`). */
    notice: 'amber',
} as const;

/** Colours without a scale; allowed everywhere. */
export const fixedColours = ['white', 'black', 'transparent', 'current', 'inherit'] as const;

/** Shade up to which a background or border counts as light, and from which text counts as dark ink. */
export const LIGHT_UP_TO = 200;
export const LIGHT_BORDER_UP_TO = 300;
export const DARK_INK_FROM = 600;
