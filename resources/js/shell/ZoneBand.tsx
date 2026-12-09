import { usePage } from '@inertiajs/react';

import { t } from '../i18n';
import { zoneOf } from './props';

/**
 * The permanent band of zone V3 (okf/architecture/zones.md, Z1): shown on every page of the V3
 * build, in the shell and on pages without it (sign-in, second factor). Nothing in zone N.
 */
export default function ZoneBand() {
    if (zoneOf(usePage().props) !== 'v3') return null;
    return (
        <div data-zone="v3" className="bg-red-800 px-4 py-1 text-center text-sm font-semibold text-white">
            {t('shell.zoneV3')}
        </div>
    );
}
