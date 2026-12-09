import { Form, Head } from '@inertiajs/react';

import { t } from '../../i18n';
import ZoneBand from '../../shell/ZoneBand';
import { ActionAnchor, ActionButton, Field } from '../../ui/controls';

interface Props {
    localAccounts: boolean;
    oidc: boolean;
    status?: string | null;
}

export default function Login({ localAccounts, oidc, status }: Props) {
    return (
        <>
            <Head title={t('login.title')} />
            <ZoneBand />
            <div className="flex min-h-screen items-center justify-center bg-white px-6 text-[#1b1b18]">
                <main className="w-full max-w-sm space-y-6">
                    <h1 className="text-2xl font-semibold">{t('login.title')}</h1>

                    {status && (
                        <p role="status" className="rounded border border-amber-300 bg-amber-50 p-3 text-sm">
                            {status}
                        </p>
                    )}

                    {oidc && (
                        // A full page load: the identity provider is another site.
                        <ActionAnchor
                            uiId="login.oidc"
                            label={t('login.oidc')}
                            href="/auth/oidc/redirect"
                            className="block rounded bg-[#1b1b18] px-4 py-2 text-center font-medium text-white"
                        >
                            {t('login.oidc')}
                        </ActionAnchor>
                    )}

                    {oidc && localAccounts && <p className="text-center text-sm text-[#706f6c]">{t('login.or')}</p>}

                    {localAccounts && (
                        <Form action="/login" method="post" className="space-y-4" resetOnError={['password']}>
                            {({ errors, processing }) => (
                                <>
                                    <label className="block text-sm">
                                        {t('login.email')}
                                        <Field
                                            uiId="login.email"
                                            label={t('login.email')}
                                            labelled
                                            error={errors.email ?? null}
                                            name="email"
                                            type="email"
                                            autoComplete="username"
                                            required
                                            className="mt-1 block w-full rounded border border-[#1b1b18]/20 px-3 py-2"
                                        />
                                    </label>
                                    <label className="block text-sm">
                                        {t('login.password')}
                                        <Field
                                            uiId="login.password"
                                            label={t('login.password')}
                                            labelled
                                            error={errors.password ?? null}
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
                                    <ActionButton
                                        uiId="login.submit"
                                        label={t('login.submit')}
                                        type="submit"
                                        disabledReason={processing ? t('ui.busy') : null}
                                        className="w-full rounded border border-[#1b1b18] px-4 py-2 font-medium"
                                    />
                                </>
                            )}
                        </Form>
                    )}

                    {!oidc && !localAccounts && <p className="text-sm">{t('login.none')}</p>}
                </main>
            </div>
        </>
    );
}
