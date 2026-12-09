import type { ReactNode } from 'react';

import { t } from '../../i18n';
import Badge from '../../references/Badge';
import { type BadgeInfo, badgeStore } from '../../references/badges';
import Page from '../../shell/Page';
import Shell from '../../shell/Shell';
import { ActionLink } from '../../ui/controls';

interface Flag {
    reference: string;
    badge: BadgeInfo | null;
    flagged_by: string;
    flagged_at: string;
    lower_to: string[];
}

/** The review role's list of artifacts flagged "möglicherweise V4" (SEC-06, issue 116). */
export default function Index({ flags }: { flags: Flag[] }) {
    badgeStore.seed(flags.flatMap((flag) => (flag.badge ? [flag.badge] : [])));
    const action = 'rounded-md border px-2 py-1 text-sm hover:bg-zinc-200 dark:hover:bg-zinc-800';
    return (
        <Page title={t('v4.title')}>
            {flags.length === 0 ? (
                <p className="text-zinc-700 dark:text-zinc-300">{t('v4.empty')}</p>
            ) : (
                <ul aria-label={t('v4.title')} className="flex flex-col gap-3">
                    {flags.map((flag) => (
                        <li
                            key={flag.reference}
                            className="flex flex-col gap-2 rounded-md border border-zinc-300 p-3 dark:border-zinc-700"
                        >
                            <div className="flex flex-wrap items-center gap-2">
                                {flag.badge ? (
                                    <>
                                        <Badge badge={flag.badge} />
                                        <span>{flag.badge.title}</span>
                                    </>
                                ) : (
                                    <>
                                        <span className="font-mono">{flag.reference}</span>
                                        <span className="text-sm text-zinc-600 dark:text-zinc-400">
                                            {t('v4.hiddenForReviewer')}
                                        </span>
                                    </>
                                )}
                            </div>
                            <p className="text-sm text-zinc-600 dark:text-zinc-400">
                                {t('v4.flaggedBy', {
                                    name: flag.flagged_by,
                                    at: new Date(flag.flagged_at).toLocaleString('de-DE'),
                                })}
                            </p>
                            <div className="flex flex-wrap gap-2">
                                {flag.lower_to.map((cls) => (
                                    <ActionLink
                                        key={cls}
                                        uiId={`v4.lower-${cls}:${flag.reference}`}
                                        label={t('v4.lower', { ref: flag.reference, class: cls })}
                                        href={`/v4-flags/${flag.reference}/lower`}
                                        method="post"
                                        data={{ class: cls }}
                                        className={`${action} border-zinc-400`}
                                    />
                                ))}
                                <ActionLink
                                    uiId={`v4.delete:${flag.reference}`}
                                    label={t('v4.delete', { ref: flag.reference })}
                                    href={`/v4-flags/${flag.reference}/delete`}
                                    method="post"
                                    className={`${action} border-red-700 text-red-800 dark:border-red-400 dark:text-red-300`}
                                />
                            </div>
                        </li>
                    ))}
                </ul>
            )}
        </Page>
    );
}

Index.layout = (page: ReactNode) => <Shell>{page}</Shell>;
