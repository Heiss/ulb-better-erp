import { Head } from '@inertiajs/react';
import type { ReactNode } from 'react';

/** Title and main heading of a page inside the shell; the tab shows the German page title only. */
export default function Page({ title, children }: { title: string; children: ReactNode }) {
    return (
        <>
            <Head title={title} />
            <h1 className="mb-4 text-2xl font-semibold">{title}</h1>
            {children}
        </>
    );
}
