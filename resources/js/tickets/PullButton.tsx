import { router } from '@inertiajs/react';
import { useState } from 'react';

import { t } from '../i18n';
import { ActionButton, Alert } from '../ui/controls';
import { call, pullPath } from './routing';

/** Pulls the oldest free ticket of the space's queue for the caller and opens it (#52, TKT-10). */
export default function PullButton({ spaceId }: { spaceId: number }) {
    const [error, setError] = useState<string | null>(null);
    const [busy, setBusy] = useState(false);

    async function pull() {
        setBusy(true);
        setError(null);
        try {
            const pulled = (await call('POST', pullPath(spaceId), {})) as { ticket_id: number };
            router.visit(`/tickets/${pulled.ticket_id}`);
        } catch (failure) {
            setError(t('ticketRouting.failed', { message: (failure as Error).message }));
            setBusy(false);
        }
    }

    return (
        <div className="mb-4">
            <ActionButton
                uiId="tickets.pull"
                label={t('ticketRouting.pull')}
                disabledReason={busy ? t('ui.busy') : null}
                onPress={() => void pull()}
                className="rounded-md bg-sky-700 px-4 py-2 font-medium text-white hover:bg-sky-800 disabled:opacity-60"
            />
            {error !== null && <Alert className="mt-2">{error}</Alert>}
        </div>
    );
}
