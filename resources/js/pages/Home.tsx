import type { ReactNode } from 'react';

import { t } from '../i18n';
import Page from '../shell/Page';
import Shell from '../shell/Shell';

export default function Home() {
    return (
        <Page title={t('home.title')}>
            <p className="text-lg">{t('home.welcome')}</p>
            <p className="mt-2 text-zinc-700 dark:text-zinc-300">{t('home.intro')}</p>
        </Page>
    );
}

Home.layout = (page: ReactNode) => <Shell>{page}</Shell>;
