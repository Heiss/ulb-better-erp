import { Head, usePage } from '@inertiajs/react';
import type { ReactNode } from 'react';

import { sheet } from '../ui/surfaces';
import FlagButton from '../v4/FlagButton';

/**
 * Title and main heading of a page inside the shell, its content on the sheet (DS-SUR-01); the tab shows
 * the German page title only. The page
 * of an artifact passes its ID as `v4Reference` and gets the button "möglicherweise V4" (SEC-06, issue 116).
 */
export default function Page({
    title,
    v4Reference,
    children,
}: {
    title: string;
    v4Reference?: string;
    children: ReactNode;
}) {
    // A message the server flashed with the last redirect (shared prop `status`).
    const { status } = usePage<{ status?: string | null }>().props;
    return (
        <>
            <Head title={title} />
            <h1 className="mb-4 text-xl font-semibold text-balance">{title}</h1>
            {typeof status === 'string' && status !== '' && (
                <p
                    role="status"
                    className="mb-4 rounded border border-sky-300 bg-sky-50 p-3 text-sm dark:border-sky-700 dark:bg-sky-950"
                >
                    {status}
                </p>
            )}
            <div className={sheet}>{children}</div>
            {v4Reference !== undefined && (
                <div className="mt-6">
                    <FlagButton reference={v4Reference} />
                </div>
            )}
        </>
    );
}
