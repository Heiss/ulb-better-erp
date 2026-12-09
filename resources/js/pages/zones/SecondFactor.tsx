import { Form, Head } from '@inertiajs/react';

import { t } from '../../i18n';
import ZoneBand from '../../shell/ZoneBand';
import { ActionButton, ActionLink, Field } from '../../ui/controls';

interface Props {
    enrolled: boolean;
}

/** The second factor of zone V3, once per session (issue 16, okf/architecture/zones.md). */
export default function SecondFactor({ enrolled }: Props) {
    return (
        <>
            <Head title={t('secondFactor.title')} />
            <ZoneBand />
            <div className="flex min-h-screen items-center justify-center bg-white px-6 text-[#1b1b18]">
                <main className="w-full max-w-sm space-y-6">
                    <h1 className="text-2xl font-semibold">{t('secondFactor.title')}</h1>
                    {enrolled ? (
                        <>
                            <p className="text-sm">{t('secondFactor.intro')}</p>
                            <Form action="/zone/second-factor" method="post" className="space-y-4" resetOnError>
                                {({ errors, processing }) => (
                                    <>
                                        <label className="block text-sm">
                                            {t('secondFactor.code')}
                                            <Field
                                                uiId="second-factor.code"
                                                label={t('secondFactor.code')}
                                                labelled
                                                error={errors.code ?? null}
                                                name="code"
                                                inputMode="numeric"
                                                autoComplete="one-time-code"
                                                pattern="[0-9 ]{6,7}"
                                                maxLength={7}
                                                required
                                                autoFocus
                                                className="mt-1 block w-full rounded border border-[#1b1b18]/20 px-3 py-2 tracking-widest"
                                            />
                                        </label>
                                        {errors.code && (
                                            <p role="alert" className="text-sm text-red-700">
                                                {errors.code}
                                            </p>
                                        )}
                                        <ActionButton
                                            uiId="second-factor.submit"
                                            label={t('secondFactor.submit')}
                                            type="submit"
                                            disabledReason={processing ? t('ui.busy') : null}
                                            className="w-full rounded border border-[#1b1b18] px-4 py-2 font-medium"
                                        />
                                    </>
                                )}
                            </Form>
                        </>
                    ) : (
                        <p role="status" className="rounded border border-amber-300 bg-amber-50 p-3 text-sm">
                            {t('secondFactor.notEnrolled')}
                        </p>
                    )}
                    <ActionLink
                        uiId="second-factor.logout"
                        label={t('secondFactor.logout')}
                        href="/logout"
                        method="post"
                        className="text-sm underline"
                    />
                </main>
            </div>
        </>
    );
}
