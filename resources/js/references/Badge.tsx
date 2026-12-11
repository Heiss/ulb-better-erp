import { useRef, useState } from 'react';

import { t } from '../i18n';
import type { BadgeInfo } from './badges';
import { ActionButton, ActionLink } from '../ui/controls';
import RefText from './RefText';
import { primaryAction } from '../ui/surfaces';

/** An ID as a badge; a click opens its short info, "Groß öffnen" goes to its page (UX-05). */
export default function Badge({ badge }: { badge: BadgeInfo }) {
    const dialog = useRef<HTMLDialogElement>(null);
    // The summary's own badges load only once the short info is open, so one badge never fetches a chain.
    const [open, setOpen] = useState(false);
    const show = () => {
        setOpen(true);
        dialog.current?.showModal();
    };
    return (
        <>
            <ActionButton
                uiId={`references.badge:${badge.id}`}
                label={t('references.openShort', { ref: badge.id })}
                aria-haspopup="dialog"
                expanded={open}
                title={badge.title}
                onPress={show}
                className="mx-0.5 inline-flex items-center rounded-md border border-sky-300 bg-sky-50 px-1.5 font-mono text-sm text-sky-900 hover:bg-sky-100 dark:border-sky-700 dark:bg-sky-950 dark:text-sky-100 dark:hover:bg-sky-900"
            >
                {badge.id}
            </ActionButton>
            <dialog
                ref={dialog}
                onClose={() => setOpen(false)}
                aria-labelledby={`badge-${badge.id}`}
                className="m-auto w-full max-w-md rounded-lg border border-zinc-300 bg-white p-4 text-zinc-900 backdrop:bg-black/40 dark:border-zinc-700 dark:bg-zinc-900 dark:text-zinc-100"
            >
                <p className="text-sm text-zinc-600 dark:text-zinc-400">
                    {badge.kind} · {t('references.class', { class: badge.class })}
                </p>
                <h2 id={`badge-${badge.id}`} className="mt-1 text-lg font-semibold">
                    <span className="font-mono">{badge.id}</span> {badge.title}
                </h2>
                {open && badge.summary !== '' && (
                    <p className="mt-2">
                        <RefText text={badge.summary} />
                    </p>
                )}
                <div className="mt-4 flex justify-end gap-2">
                    <ActionButton
                        uiId={`references.close:${badge.id}`}
                        label={t('references.close')}
                        onPress={() => dialog.current?.close()}
                        className="rounded-md px-3 py-1.5 hover:bg-zinc-200 dark:hover:bg-zinc-800"
                    />
                    <ActionLink
                        uiId={`references.open-full:${badge.id}`}
                        label={t('references.openFull')}
                        href={badge.url}
                        onPress={() => dialog.current?.close()}
                        className={`${primaryAction} px-3 py-1.5`}
                    />
                </div>
            </dialog>
        </>
    );
}
