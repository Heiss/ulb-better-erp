import { Form } from '@inertiajs/react';
import type { ReactNode } from 'react';

import { size } from '../../files/size';
import { t, type TextKey } from '../../i18n';
import Page from '../../shell/Page';
import Shell from '../../shell/Shell';
import { ActionAnchor, ActionButton, ActionLink, Field } from '../../ui/controls';

type Origin = 'upload' | 'work-item' | 'wiki' | 'chat' | 'ticket';
type Sort = 'name' | 'newest' | 'largest';

interface FileRow {
    id: number;
    name: string;
    size: number;
    content_type: string;
    origin: Origin;
    uploaded_by: { id: number; name: string | null } | null;
    uploaded_at: string;
}

interface Props {
    space: { id: number; name: string; class: string };
    files: FileRow[];
    sort: Sort;
    sorts: Sort[];
    can_upload: boolean;
    max_bytes: number;
}

const originLabel: Record<Origin, TextKey> = {
    upload: 'files.origin.upload',
    'work-item': 'files.origin.workItem',
    wiki: 'files.origin.wiki',
    chat: 'files.origin.chat',
    ticket: 'files.origin.ticket',
};

const sortLabel: Record<Sort, TextKey> = {
    name: 'files.sort.name',
    newest: 'files.sort.newest',
    largest: 'files.sort.largest',
};

// The files of a space (issue 33, CHT-07, GRD-04): sorted list, origin badge, details on hover or focus;
// a touch screen cannot hover, so there the details always show.
export default function Index({ space, files, sort, sorts, can_upload, max_bytes }: Props) {
    return (
        <Page title={t('files.title', { space: space.name })}>
            <nav aria-label={t('files.sortBy')} className="mb-4 flex flex-wrap items-center gap-2 text-sm">
                <span>{t('files.sortBy')}</span>
                {sorts.map((key) => (
                    <ActionLink
                        key={key}
                        uiId={`files.sort:${key}`}
                        label={t(sortLabel[key])}
                        href={`/files/spaces/${space.id}?sort=${key}`}
                        aria-current={key === sort ? 'true' : undefined}
                        className={`rounded-md border px-2 py-1 ${key === sort ? 'border-sky-700 font-semibold' : 'border-zinc-300 dark:border-zinc-600'}`}
                    />
                ))}
            </nav>

            {files.length === 0 ? (
                <p className="text-zinc-700 dark:text-zinc-300">{t('files.empty')}</p>
            ) : (
                <ul aria-label={t('files.list')} className="flex flex-col gap-2">
                    {files.map((file) => (
                        <li
                            key={file.id}
                            className="group relative flex flex-wrap items-center gap-2 rounded-md border border-zinc-300 p-2 dark:border-zinc-700"
                        >
                            <span
                                data-origin={file.origin}
                                className="rounded bg-zinc-200 px-2 py-0.5 text-xs font-medium dark:bg-zinc-700"
                            >
                                {t(originLabel[file.origin])}
                            </span>
                            {/* A full page load: the download is a file, not a page. */}
                            <ActionAnchor
                                uiId={`files.download:${file.id}`}
                                label={t('files.download', { name: file.name })}
                                href={`/files/spaces/${space.id}/${file.id}`}
                                className="underline"
                            >
                                {file.name}
                            </ActionAnchor>
                            <dl
                                aria-label={t('files.details', { name: file.name })}
                                className="hidden w-full grid-cols-[auto_1fr] gap-x-3 text-sm text-zinc-700 group-focus-within:grid group-hover:grid [@media(hover:none)]:grid dark:text-zinc-300"
                            >
                                <dt>{t('files.size')}</dt>
                                <dd>{size(file.size)}</dd>
                                <dt>{t('files.type')}</dt>
                                <dd>{file.content_type}</dd>
                                <dt>{t('files.uploadedBy')}</dt>
                                <dd>
                                    {file.uploaded_by
                                        ? (file.uploaded_by.name ?? t('files.unknownUser'))
                                        : t('files.somePerson')}
                                </dd>
                                <dt>{t('files.uploadedAt')}</dt>
                                <dd>{new Date(file.uploaded_at).toLocaleString('de-DE')}</dd>
                            </dl>
                        </li>
                    ))}
                </ul>
            )}

            <h2 className="mt-6 mb-2 text-lg font-semibold">{t('files.upload')}</h2>
            <Form action={`/files/spaces/${space.id}`} method="post" className="flex flex-wrap items-end gap-2">
                {({ errors, processing }) => (
                    <>
                        <label className="block text-sm">
                            {t('files.choose', { max: size(max_bytes) })}
                            <Field
                                uiId="files.file"
                                label={t('files.choose', { max: size(max_bytes) })}
                                labelled
                                error={errors.file ?? null}
                                name="file"
                                type="file"
                                required
                                disabled={!can_upload}
                                className="mt-1 block"
                            />
                        </label>
                        <ActionButton
                            uiId="files.submit"
                            label={processing ? t('ui.busy') : t('files.submit')}
                            type="submit"
                            disabledReason={can_upload ? (processing ? t('ui.busy') : null) : t('files.noRight')}
                            className="rounded-md bg-sky-700 px-4 py-2 font-medium text-white hover:bg-sky-800 disabled:opacity-60"
                        />
                        {errors.file && (
                            <p role="alert" className="w-full text-sm text-red-700 dark:text-red-300">
                                {errors.file}
                            </p>
                        )}
                    </>
                )}
            </Form>
        </Page>
    );
}

Index.layout = (page: ReactNode) => <Shell>{page}</Shell>;
