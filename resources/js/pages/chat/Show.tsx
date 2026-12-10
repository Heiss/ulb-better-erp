import type { ReactNode } from 'react';

import { t } from '../../i18n';
import Page from '../../shell/Page';
import Shell from '../../shell/Shell';

// The slot "Chat" of a space (CHT-01): the page names the space, the chat column shows its chat.
export default function Show({ space }: { space: { id: number; name: string } }) {
    return (
        <Page title={t('chat.pageTitle', { space: space.name })}>
            <p className="text-zinc-700 dark:text-zinc-300">{t('chat.pageIntro')}</p>
        </Page>
    );
}

Show.layout = (page: ReactNode) => <Shell>{page}</Shell>;
