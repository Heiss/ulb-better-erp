import { Form, Head } from '@inertiajs/react';

interface Props {
    localAccounts: boolean;
    oidc: boolean;
    status?: string | null;
}

// German texts; they move into resources/js/i18n/de.ts once the shell's
// i18n module is on main (okf/architecture/identity.md).
const text = {
    title: 'Anmelden',
    oidc: 'Mit dem Organisationskonto anmelden',
    or: 'oder mit einem lokalen Konto',
    email: 'E-Mail-Adresse',
    password: 'Passwort',
    submit: 'Anmelden',
    none: 'Die Anmeldung ist nicht eingerichtet. Bitte wenden Sie sich an die Administration.',
};

export default function Login({ localAccounts, oidc, status }: Props) {
    return (
        <>
            <Head title={text.title} />
            <div className="flex min-h-screen items-center justify-center bg-white px-6 text-[#1b1b18]">
                <main className="w-full max-w-sm space-y-6">
                    <h1 className="text-2xl font-semibold">{text.title}</h1>

                    {status && (
                        <p role="status" className="rounded border border-amber-300 bg-amber-50 p-3 text-sm">
                            {status}
                        </p>
                    )}

                    {oidc && (
                        // A full page load: the identity provider is another site.
                        <a
                            href="/auth/oidc/redirect"
                            className="block rounded bg-[#1b1b18] px-4 py-2 text-center font-medium text-white"
                        >
                            {text.oidc}
                        </a>
                    )}

                    {oidc && localAccounts && <p className="text-center text-sm text-[#706f6c]">{text.or}</p>}

                    {localAccounts && (
                        <Form action="/login" method="post" className="space-y-4" resetOnError={['password']}>
                            {({ errors, processing }) => (
                                <>
                                    <label className="block text-sm">
                                        {text.email}
                                        <input
                                            name="email"
                                            type="email"
                                            autoComplete="username"
                                            required
                                            className="mt-1 block w-full rounded border border-[#1b1b18]/20 px-3 py-2"
                                        />
                                    </label>
                                    <label className="block text-sm">
                                        {text.password}
                                        <input
                                            name="password"
                                            type="password"
                                            autoComplete="current-password"
                                            required
                                            className="mt-1 block w-full rounded border border-[#1b1b18]/20 px-3 py-2"
                                        />
                                    </label>
                                    {(errors.email ?? errors.password) && (
                                        <p role="alert" className="text-sm text-red-700">
                                            {errors.email ?? errors.password}
                                        </p>
                                    )}
                                    <button
                                        type="submit"
                                        disabled={processing}
                                        className="w-full rounded border border-[#1b1b18] px-4 py-2 font-medium"
                                    >
                                        {text.submit}
                                    </button>
                                </>
                            )}
                        </Form>
                    )}

                    {!oidc && !localAccounts && <p className="text-sm">{text.none}</p>}
                </main>
            </div>
        </>
    );
}
