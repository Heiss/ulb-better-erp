import { useForm } from '@inertiajs/react';
import { type FormEvent, useId, useState } from 'react';

import { t } from '../i18n';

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
            <button
                type="button"
                onClick={() => setAsking(true)}
                className="rounded-md border border-red-700 px-3 py-1.5 text-sm text-red-800 hover:bg-red-50 dark:border-red-400 dark:text-red-300 dark:hover:bg-red-950"
            >
                {t('v4.flag')}
            </button>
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
                <button
                    type="submit"
                    disabled={form.processing}
                    className="rounded-md bg-red-700 px-3 py-1.5 text-sm text-white hover:bg-red-800 disabled:opacity-50"
                >
                    {t('v4.confirm')}
                </button>
                <button
                    type="button"
                    onClick={() => setAsking(false)}
                    className="rounded-md px-3 py-1.5 text-sm hover:bg-zinc-200 dark:hover:bg-zinc-800"
                >
                    {t('v4.cancel')}
                </button>
            </div>
        </form>
    );
}
