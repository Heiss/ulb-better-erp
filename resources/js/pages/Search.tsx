import type { ReactNode } from 'react';

import { t } from '../i18n';
import Page from '../shell/Page';
import Shell from '../shell/Shell';

// Hits come with the search over artifacts (G4); until then there is nothing to find.
export default function Search({ query }: { query: string }) {
    return (
        <Page title={t('search.title')}>
            <p className="text-zinc-700 dark:text-zinc-300">
                {query === '' ? t('search.prompt') : t('search.noHits', { query })}
            </p>
        </Page>
    );
}

Search.layout = (page: ReactNode) => <Shell>{page}</Shell>;
