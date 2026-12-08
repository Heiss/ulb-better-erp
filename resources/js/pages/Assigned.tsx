import type { ReactNode } from 'react';

import { t } from '../i18n';
import Page from '../shell/Page';
import Shell from '../shell/Shell';

// Lists work items once the work-items bundle exists; until then nothing can be assigned.
export default function Assigned() {
    return (
        <Page title={t('assigned.title')}>
            <p className="text-zinc-700 dark:text-zinc-300">{t('assigned.empty')}</p>
        </Page>
    );
}

Assigned.layout = (page: ReactNode) => <Shell>{page}</Shell>;
