import { usePage } from '@inertiajs/react';
import { type ReactNode, useEffect } from 'react';

import { t } from '../../i18n';
import { germanDate, markSeen, newestOf } from '../../shell/changelog';
import Page from '../../shell/Page';
import Shell from '../../shell/Shell';

type Kind = 'neu' | 'geändert' | 'behoben';

interface Entry {
    text: string;
    reason: string | null;
}

interface Version {
    id: string;
    version: string | null;
    date: string | null;
    groups: { kind: Kind; entries: Entry[] }[];
}

interface Props {
    changelog: { current: string | null; versions: Version[] };
}

const KIND_TITLE = {
    neu: 'changelog.kindNew',
    geändert: 'changelog.kindChanged',
    behoben: 'changelog.kindFixed',
} as const;

function heading(version: Version): string {
    if (version.version === null) return t('changelog.coming');
    return version.date
        ? t('changelog.versionWithDate', { version: version.version, date: germanDate(version.date) })
        : t('changelog.version', { version: version.version });
}

/** "Änderungen": what changed in each version and why (CHG-02, CHG-03, CHG-06). Plain text only. */
export default function Index({ changelog }: Props) {
    const newest = newestOf(usePage().props);
    useEffect(() => markSeen(window.localStorage, newest), [newest]);

    return (
        <Page title={t('changelog.title')}>
            <p className="text-zinc-700 dark:text-zinc-300">
                {changelog.current
                    ? t('changelog.current', { version: changelog.current })
                    : t('changelog.development')}
            </p>
            {changelog.versions.length === 0 && (
                <p className="mt-4 text-zinc-700 dark:text-zinc-300">{t('changelog.empty')}</p>
            )}
            {changelog.versions.map((version) => (
                <section key={version.id} aria-labelledby={`v-${version.id}`} className="mt-6">
                    <h2 id={`v-${version.id}`} className="text-lg font-semibold">
                        {heading(version)}
                    </h2>
                    {version.groups.map((group) => (
                        <div key={group.kind} className="mt-3">
                            <h3 className="font-semibold text-zinc-700 dark:text-zinc-300">
                                {t(KIND_TITLE[group.kind])}
                            </h3>
                            <ul className="mt-1 flex flex-col gap-3">
                                {group.entries.map((entry, index) => (
                                    <li key={index} className="max-w-prose">
                                        <p>{entry.text}</p>
                                        {entry.reason && (
                                            <p className="mt-1 text-sm text-zinc-700 dark:text-zinc-300">
                                                <span className="font-semibold">{t('changelog.why')}</span>{' '}
                                                {entry.reason}
                                            </p>
                                        )}
                                    </li>
                                ))}
                            </ul>
                        </div>
                    ))}
                </section>
            ))}
        </Page>
    );
}

Index.layout = (page: ReactNode) => <Shell>{page}</Shell>;
