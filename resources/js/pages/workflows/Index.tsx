import { router } from '@inertiajs/react';
import { useState, type FormEvent, type ReactNode } from 'react';

import { t } from '../../i18n';
import Page from '../../shell/Page';
import Shell from '../../shell/Shell';
import { ActionButton, ActionLink, Alert, Field } from '../../ui/controls';
import { primaryAction } from '../../ui/surfaces';
import { bindingsPath, call, starter, textOf, workflowsPath, type Action } from '../../workflows/api';

interface Summary {
    id: number;
    key: string;
    name: string;
    version: number;
    states: number;
    bound_to: string[];
}

interface Binding {
    artifact_type: string;
    label: string;
    workflow_id: number | null;
}

interface Props {
    workflows: Summary[];
    bindings: Binding[];
    can_manage: boolean;
    max_label: number;
}

const field =
    'mt-1 block w-full rounded-md border border-zinc-300 bg-white px-3 py-2 dark:border-zinc-600 dark:bg-zinc-900';

// The workflows and which artifact type runs on which (issue 38, WF-01); changes go through the commands.
export default function Index({ workflows, bindings, can_manage, max_label }: Props) {
    const [error, setError] = useState<string | null>(null);
    const [busy, setBusy] = useState(false);
    const noRight = can_manage ? null : t('workflows.noRight');

    async function run(action: Action, then: (answer: unknown) => void) {
        setBusy(true);
        setError(null);
        try {
            then(await action());
        } catch (failure) {
            setError(t('workflows.failed', { message: (failure as Error).message }));
        }
        setBusy(false);
    }

    function createWorkflow(event: FormEvent<HTMLFormElement>) {
        event.preventDefault();
        const form = new FormData(event.currentTarget);
        const body = {
            key: textOf(form, 'key'),
            name: textOf(form, 'name'),
            definition: starter(),
        };
        void run(
            () => call('POST', workflowsPath, body),
            (answer) => router.visit(`/workflows/${(answer as { id: number }).id}`),
        );
    }

    function bind(artifactType: string, workflowId: number | null) {
        void run(
            () => call('PUT', bindingsPath, { artifact_type: artifactType, workflow_id: workflowId }),
            () => router.reload(),
        );
    }

    return (
        <Page title={t('workflows.title')}>
            <p className="mb-4 max-w-3xl text-zinc-700 dark:text-zinc-300">{t('workflows.intro')}</p>
            {error !== null && <Alert className="mb-4">{error}</Alert>}
            {workflows.length === 0 ? (
                <p className="mb-6">{t('workflows.empty')}</p>
            ) : (
                <ul aria-label={t('workflows.list')} className="mb-6 flex flex-col gap-2">
                    {workflows.map((workflow) => (
                        <li
                            key={workflow.id}
                            className="flex flex-wrap items-center gap-3 rounded-md border border-zinc-300 p-3 dark:border-zinc-700"
                        >
                            <ActionLink
                                uiId={`workflows.open:${workflow.key}`}
                                label={t('workflows.open', { name: workflow.name })}
                                href={`/workflows/${workflow.id}`}
                                className="inline-flex min-h-6 items-center font-semibold underline"
                            >
                                {workflow.name}
                            </ActionLink>
                            <span className="text-sm text-zinc-600 dark:text-zinc-400">
                                {t('workflows.version', { version: String(workflow.version) })}
                            </span>
                            <span className="text-sm text-zinc-600 dark:text-zinc-400">
                                {t('workflows.states', { count: String(workflow.states) })}
                            </span>
                            <span className="text-sm text-zinc-600 dark:text-zinc-400">
                                {workflow.bound_to.length === 0
                                    ? t('workflows.unbound')
                                    : t('workflows.boundTo', { types: workflow.bound_to.join(', ') })}
                            </span>
                        </li>
                    ))}
                </ul>
            )}

            <h2 className="mb-1 text-lg font-semibold">{t('workflows.bindings')}</h2>
            <p className="mb-3 text-sm text-zinc-700 dark:text-zinc-300">{t('workflows.bindingsIntro')}</p>
            <ul aria-label={t('workflows.bindings')} className="mb-6 flex flex-col gap-2">
                {bindings.map((binding) => {
                    const current = workflows.find((workflow) => workflow.id === binding.workflow_id);
                    return (
                        <li
                            key={binding.artifact_type}
                            className="flex flex-wrap items-center gap-2 rounded-md border border-zinc-300 p-2 dark:border-zinc-700"
                        >
                            <span className="min-w-40 font-medium">
                                {binding.label} ({binding.artifact_type})
                            </span>
                            <span className="text-sm">{current?.name ?? t('workflows.bindingNone')}</span>
                            {workflows.map((workflow) => (
                                <ActionButton
                                    key={workflow.id}
                                    uiId={`workflows.bind:${binding.artifact_type}-${workflow.key}`}
                                    label={t('workflows.bindTo', { type: binding.artifact_type, name: workflow.name })}
                                    disabledReason={
                                        noRight ??
                                        (busy
                                            ? t('ui.busy')
                                            : workflow.id === binding.workflow_id
                                              ? t('workflows.current')
                                              : null)
                                    }
                                    onPress={() => bind(binding.artifact_type, workflow.id)}
                                    className="rounded-md border border-zinc-300 px-2 py-1 text-sm dark:border-zinc-600"
                                >
                                    {workflow.name}
                                </ActionButton>
                            ))}
                            <ActionButton
                                uiId={`workflows.unbind:${binding.artifact_type}`}
                                label={t('workflows.unbind', { type: binding.artifact_type })}
                                disabledReason={
                                    noRight ??
                                    (busy ? t('ui.busy') : binding.workflow_id === null ? t('workflows.current') : null)
                                }
                                onPress={() => bind(binding.artifact_type, null)}
                                className="rounded-md border border-zinc-300 px-2 py-1 text-sm dark:border-zinc-600"
                            >
                                {t('workflows.bindingNone')}
                            </ActionButton>
                        </li>
                    );
                })}
            </ul>

            <h2 className="mb-2 text-lg font-semibold">{t('workflows.create')}</h2>
            {can_manage ? (
                <form onSubmit={createWorkflow} className="flex max-w-xl flex-col gap-3">
                    <label className="block text-sm">
                        {t('workflows.key')}
                        <Field
                            uiId="workflows.key"
                            label={t('workflows.key')}
                            labelled
                            name="key"
                            required
                            maxLength={48}
                            pattern="[a-z][a-z0-9_.]*"
                            className={field}
                        />
                    </label>
                    <label className="block text-sm">
                        {t('workflows.name')}
                        <Field
                            uiId="workflows.name"
                            label={t('workflows.name')}
                            labelled
                            name="name"
                            required
                            maxLength={max_label}
                            className={field}
                        />
                    </label>
                    <ActionButton
                        uiId="workflows.create"
                        label={t('workflows.createSubmit')}
                        type="submit"
                        disabledReason={busy ? t('ui.busy') : null}
                        className={`${primaryAction} self-start px-4 py-2`}
                    />
                </form>
            ) : (
                <p className="text-sm text-zinc-700 dark:text-zinc-300">{t('workflows.noRight')}</p>
            )}
        </Page>
    );
}

Index.layout = (page: ReactNode) => <Shell>{page}</Shell>;
