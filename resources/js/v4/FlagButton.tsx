import { useForm } from '@inertiajs/react';
import { type FormEvent, useId, useState } from 'react';

import { t } from '../i18n';
import { ActionButton } from '../ui/controls';

/**
 * The button "möglicherweise V4" (SEC-06, issue 116) for the page of any artifact: a first click
 * explains what happens, the second flags it. The server hides the artifact at once, for the user too,
 * and sends them to the start page.
 */
export default function FlagButton({ reference }: { reference: string }) {
    const [asking, setAsking] = useState(false);
    const form = useForm({ reference });
    const hint = useId();
    const submit = (event: FormEvent) => {
        event.preventDefault();
        form.post('/v4-flags');
    };
    if (!asking) {
        return (
            <ActionButton
                uiId="v4.flag"
                label={t('v4.flag')}
                expanded={false}
                onPress={() => setAsking(true)}
                className="rounded-md border border-red-700 px-3 py-1.5 text-sm text-red-800 hover:bg-red-50 dark:border-red-400 dark:text-red-300 dark:hover:bg-red-950"
            />
        );
    }
    return (
        <form
            onSubmit={submit}
            aria-describedby={hint}
            className="flex flex-col gap-2 rounded-md border border-red-700 p-3 dark:border-red-400"
        >
            <p id={hint} className="text-sm">
                {t('v4.flagHint')}
            </p>
            <div className="flex flex-wrap gap-2">
                <ActionButton
                    uiId="v4.flag-confirm"
                    label={t('v4.confirm')}
                    type="submit"
                    disabledReason={form.processing ? t('ui.busy') : null}
                    className="rounded-md bg-red-700 px-3 py-1.5 text-sm text-white hover:bg-red-800 disabled:opacity-50"
                />
                <ActionButton
                    uiId="v4.flag-cancel"
                    label={t('v4.cancel')}
                    onPress={() => setAsking(false)}
                    className="rounded-md px-3 py-1.5 text-sm hover:bg-zinc-200 dark:hover:bg-zinc-800"
                />
            </div>
        </form>
    );
}
