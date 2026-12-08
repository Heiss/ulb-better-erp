import { Head, usePage } from '@inertiajs/react';

import { appName } from './props';
import type { ReactNode } from 'react';

/** Title and main heading of a page inside the shell. */
export default function Page({ title, children }: { title: string; children: ReactNode }) {
    const name = appName(usePage().props as Record<string, unknown>);
    return (
        <>
            <Head title={name ? `${title} · ${name}` : title} />
            <h1 className="mb-4 text-2xl font-semibold">{title}</h1>
            {children}
        </>
    );
}
