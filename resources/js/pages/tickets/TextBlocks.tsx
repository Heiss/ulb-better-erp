import { router } from '@inertiajs/react';
import { useState, type FormEvent, type ReactNode } from 'react';

import { t } from '../../i18n';
import Page from '../../shell/Page';
import Shell from '../../shell/Shell';
import { send, textOf } from '../../tickets/api';
import { blocksPath } from '../../tickets/handling';
import { ActionButton, ActionLink, Field, TextArea } from '../../ui/controls';

interface Block {
    id: number;
    title: string;
    body: string;
}

interface Props {
    space: { id: number; name: string };
    manages: boolean;
    text_blocks: Block[];
    placeholders: string[];
    limits: { title: number; body: number };
}

const input =
    'mt-1 block w-full rounded-md border border-zinc-300 bg-white px-3 py-2 dark:border-zinc-600 dark:bg-zinc-900';

interface FormProps {
    spaceId: number;
    block: Block | null;
    limits: Props['limits'];
    onDone: () => void;
}

/** Creates a text block, or changes `block`. */
function BlockForm({ spaceId, block, limits, onDone }: FormProps) {
    const [error, setError] = useState<string | null>(null);
    const [busy, setBusy] = useState(false);
    const key = block === null ? 'new' : block.id.toString();

    async function save(event: FormEvent<HTMLFormElement>) {
        event.preventDefault();
        const element = event.currentTarget;
        const form = new FormData(element);
        setBusy(true);
        setError(null);
        try {
            const body = { title: textOf(form, 'title'), body: textOf(form, 'body') };
            if (block === null) {
                await send('POST', blocksPath(spaceId), body);
                element.reset();
            } else {
                await send('PUT', blocksPath(spaceId, block.id), body);
            }
            onDone();
            router.reload();
        } catch (failure) {
            setError(t('tickets.failed', { message: (failure as Error).message }));
        }
        setBusy(false);
    }

    return (
        <form onSubmit={(event) => void save(event)} className="flex max-w-2xl flex-col gap-3">
            <label className="block text-sm">
                {t('ticketHandling.title')}
                <Field
                    uiId={`tickets.text-block-title:${key}`}
                    label={t('ticketHandling.title')}
                    labelled
                    name="title"
                    defaultValue={block?.title ?? ''}
                    maxLength={limits.title}
                    required
                    className={input}
                />
            </label>
            <label className="block text-sm">
                {t('ticketHandling.body')}
                <TextArea
                    uiId={`tickets.text-block-body:${key}`}
                    label={t('ticketHandling.body')}
                    labelled
                    name="body"
                    defaultValue={block?.body ?? ''}
                    maxLength={limits.body}
                    rows={5}
                    required
                    className={input}
                />
            </label>
            {error !== null && (
                <p role="alert" className="text-sm text-red-700 dark:text-red-300">
                    {error}
                </p>
            )}
            <ActionButton
                uiId={`tickets.text-block-save:${key}`}
                label={block === null ? t('ticketHandling.add') : t('ticketHandling.save')}
                type="submit"
                disabledReason={busy ? t('ui.busy') : null}
                className="self-start rounded-md bg-sky-700 px-4 py-2 font-medium text-white hover:bg-sky-800 disabled:opacity-60"
            />
        </form>
    );
}

/** The text blocks of a space's team (#50, TKT-05): prepared answers with placeholders. */
export default function TextBlocks({ space, manages, text_blocks, placeholders, limits }: Props) {
    const [editing, setEditing] = useState<number | null>(null);
    const [error, setError] = useState<string | null>(null);

    async function remove(block: Block) {
        setError(null);
        try {
            await send('DELETE', blocksPath(space.id, block.id), {});
            router.reload();
        } catch (failure) {
            setError(t('tickets.failed', { message: (failure as Error).message }));
        }
    }

    return (
        <Page title={t('ticketHandling.pageTitle', { space: space.name })}>
            <p className="mb-2">
                <ActionLink
                    uiId="tickets.back-to-queue"
                    label={t('ticketHandling.back')}
                    href={`/tickets/spaces/${space.id}`}
                    className="inline-flex min-h-6 items-center underline"
                />
            </p>
            <p className="mb-4 text-zinc-700 dark:text-zinc-300">
                {t('ticketHandling.intro')} <code>{placeholders.join(' ')}</code>
            </p>
            {error !== null && (
                <p role="alert" className="mb-4 text-sm text-red-700 dark:text-red-300">
                    {error}
                </p>
            )}
            {text_blocks.length === 0 ? (
                <p className="mb-6 text-zinc-700 dark:text-zinc-300">{t('ticketHandling.none')}</p>
            ) : (
                <ul aria-label={t('ticketHandling.textBlocks')} className="mb-6 flex flex-col gap-3">
                    {text_blocks.map((block) => (
                        <li key={block.id} className="rounded-md border border-zinc-300 p-3 dark:border-zinc-700">
                            <h2 className="font-semibold">{block.title}</h2>
                            <p className="mb-2 whitespace-pre-wrap">{block.body}</p>
                            {manages && (
                                <div className="flex flex-wrap gap-2">
                                    <ActionButton
                                        uiId={`tickets.text-block-edit:${block.id}`}
                                        label={t('ticketHandling.edit', { title: block.title })}
                                        expanded={editing === block.id}
                                        onPress={() => setEditing(editing === block.id ? null : block.id)}
                                        className="rounded-md border border-zinc-400 px-3 py-1"
                                    />
                                    <ActionButton
                                        uiId={`tickets.text-block-remove:${block.id}`}
                                        label={t('ticketHandling.remove', { title: block.title })}
                                        onPress={() => void remove(block)}
                                        className="rounded-md border border-red-400 px-3 py-1 text-red-800 dark:text-red-200"
                                    />
                                </div>
                            )}
                            {manages && editing === block.id && (
                                <div className="mt-3">
                                    <BlockForm
                                        spaceId={space.id}
                                        block={block}
                                        limits={limits}
                                        onDone={() => setEditing(null)}
                                    />
                                </div>
                            )}
                        </li>
                    ))}
                </ul>
            )}
            {manages && (
                <section aria-labelledby="text-block-new">
                    <h2 id="text-block-new" className="mb-2 text-lg font-semibold">
                        {t('ticketHandling.newBlock')}
                    </h2>
                    <BlockForm spaceId={space.id} block={null} limits={limits} onDone={() => undefined} />
                </section>
            )}
        </Page>
    );
}

TextBlocks.layout = (page: ReactNode) => <Shell>{page}</Shell>;
