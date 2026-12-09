import { Head, usePage } from '@inertiajs/react';
import type { ReactNode } from 'react';

/** Title and main heading of a page inside the shell; the tab shows the German page title only. */
export default function Page({ title, children }: { title: string; children: ReactNode }) {
    // A message the server flashed with the last redirect (shared prop `status`).
    const { status } = usePage<{ status?: string | null }>().props;
    return (
        <>
            <Head title={title} />
            <h1 className="mb-4 text-2xl font-semibold">{title}</h1>
            {typeof status === 'string' && status !== '' && (
                <p role="status" className="mb-4 rounded border border-sky-300 bg-sky-50 p-3 text-sm dark:bg-sky-950">
                    {status}
                </p>
            )}
            {children}
        </>
    );
}
