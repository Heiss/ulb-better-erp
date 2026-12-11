import { t } from '../i18n';
import { ActionLink } from '../ui/controls';

export const ACCESSIBILITY_PATH = '/barrierefreiheit';

/** "Barrierefreiheit" at the same place on every page (WCAG 3.2.6, DS-LAY-05): in the shell and on pages without it. */
export default function AccessibilityLink({ current = false }: { current?: boolean }) {
    return (
        <ActionLink
            uiId="shell.accessibility"
            label={t('shell.accessibility')}
            href={ACCESSIBILITY_PATH}
            aria-current={current ? 'page' : undefined}
            className={`block rounded-md px-3 py-2 text-sm underline hover:bg-zinc-200 dark:hover:bg-zinc-800 ${current ? 'font-semibold' : ''}`}
        />
    );
}
