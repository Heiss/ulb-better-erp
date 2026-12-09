import { Link, router, usePage } from '@inertiajs/react';
import { useEffect, useState, type ReactNode } from 'react';

import { t } from '../i18n';
import { CHANGELOG_PATH, newestOf, unseen } from './changelog';
import { NARROW_WIDTH, chatOpen, storeChatOpen } from './chat';
import { navigation } from './navigation';
import { appliedTheme, applyTheme, storeTheme, type Theme } from './theme';
import { spacesOf, userName, zoneLinkOf, zoneOf } from './props';
import ZoneBand from './ZoneBand';

const storage = () => window.localStorage;

/**
 * The application frame: left navigation, the work area, and the chat column on the right
 * that nothing covers (UX-01..06, WI-02, CHT-02). Used as a persistent layout by every page.
 */
export default function Shell({ children }: { children: ReactNode }) {
    const [chat, setChat] = useState(() => chatOpen(storage(), window.innerWidth));
    const narrow = useNarrow();
    const toggleChat = () => {
        storeChatOpen(storage(), !chat);
        setChat(!chat);
    };

    return (
        <div className="flex h-dvh flex-col">
            <ZoneBand />
            {narrow ? (
                <PhoneLayout chat={chat} setChat={setChat} toggleChat={toggleChat}>
                    {children}
                </PhoneLayout>
            ) : (
                <div
                    className={`grid min-h-0 flex-1 ${chat ? 'grid-cols-[16rem_minmax(0,1fr)_20rem]' : 'grid-cols-[16rem_minmax(0,1fr)_3rem]'}`}
                >
                    <Navigation />
                    {/* Focusable, so a long page scrolls with the keyboard too (WCAG 2.1.1, found on "Änderungen"). */}
                    <div className="min-w-0 overflow-y-auto" tabIndex={0}>
                        <Main>{children}</Main>
                    </div>
                    <ChatColumn open={chat} onToggle={toggleChat} />
                </div>
            )}
        </div>
    );
}

/** On a phone the open chat takes most of the width beside the work area; the menu opens above the work area. */
function PhoneLayout({
    chat,
    setChat,
    toggleChat,
    children,
}: {
    chat: boolean;
    setChat: (open: boolean) => void;
    toggleChat: () => void;
    children: ReactNode;
}) {
    const [menuOpen, setMenuOpen] = useState(false);
    const url = usePage().url;
    useEffect(() => setMenuOpen(false), [url]);

    return (
        <>
            <header className="flex items-center gap-2 border-b border-zinc-200 px-3 py-2 dark:border-zinc-700">
                <button
                    type="button"
                    className="rounded px-3 py-2 font-medium hover:bg-zinc-100 dark:hover:bg-zinc-800"
                    aria-expanded={menuOpen}
                    aria-controls={menuOpen ? 'hauptnavigation' : undefined}
                    onClick={() => {
                        // The menu needs the width; the chat makes room without changing the stored choice.
                        if (!menuOpen) setChat(false);
                        setMenuOpen(!menuOpen);
                    }}
                >
                    {menuOpen ? t('shell.closeMenu') : t('shell.menu')}
                </button>
            </header>
            <div
                className={`grid min-h-0 flex-1 ${chat ? 'grid-cols-[minmax(0,1fr)_85%]' : 'grid-cols-[minmax(0,1fr)_3rem]'}`}
            >
                <div
                    className={`min-w-0 ${chat ? 'overflow-hidden' : 'overflow-y-auto'}`}
                    tabIndex={chat ? undefined : 0}
                >
                    {menuOpen && <Navigation />}
                    <Main>{children}</Main>
                </div>
                <ChatColumn
                    open={chat}
                    onToggle={() => {
                        setMenuOpen(false);
                        toggleChat();
                    }}
                />
            </div>
        </>
    );
}

function Main({ children }: { children: ReactNode }) {
    return (
        <main className="min-w-0 p-6" id="inhalt">
            {children}
        </main>
    );
}

function Navigation() {
    const { url, props } = usePage();
    const user = userName(props);
    const spaces = spacesOf(props);
    const zoneLink = zoneLinkOf(props);
    const [path, search = ''] = url.split('?');
    const query = new URLSearchParams(search).get('q') ?? '';

    return (
        <nav
            id="hauptnavigation"
            aria-label={t('shell.navigation')}
            className="flex min-h-0 flex-col gap-1 overflow-y-auto border-r border-zinc-200 bg-zinc-50 max-md:border-r-0 max-md:border-b p-3 dark:border-zinc-700 dark:bg-zinc-950"
        >
            <form
                action="/search"
                method="get"
                role="search"
                className="mb-2"
                onSubmit={(event) => {
                    event.preventDefault();
                    const q = new FormData(event.currentTarget).get('q');
                    router.get('/search', { q: typeof q === 'string' ? q : '' });
                }}
            >
                <input
                    type="search"
                    name="q"
                    key={query}
                    defaultValue={query}
                    aria-label={t('shell.search')}
                    placeholder={t('shell.searchPlaceholder')}
                    maxLength={200}
                    className="w-full rounded-md border border-zinc-300 bg-white px-3 py-2 placeholder:text-zinc-600 dark:border-zinc-600 dark:bg-zinc-900 dark:placeholder:text-zinc-400"
                />
            </form>
            {navigation.map((entry) => {
                const current = path === entry.href;
                return (
                    <Link
                        key={entry.href}
                        href={entry.href}
                        aria-current={current ? 'page' : undefined}
                        className={`rounded-md px-3 py-2 hover:bg-zinc-200 dark:hover:bg-zinc-800 ${current ? 'bg-zinc-200 font-semibold dark:bg-zinc-800' : ''}`}
                    >
                        {t(entry.label)}
                    </Link>
                );
            })}
            {spaces.length > 0 && (
                <section aria-labelledby="raeume" className="mt-3 flex flex-col gap-1">
                    <h2
                        id="raeume"
                        className="px-3 text-xs font-semibold tracking-wide text-zinc-600 uppercase dark:text-zinc-400"
                    >
                        {t('shell.spaces')}
                    </h2>
                    <ul className="flex flex-col gap-1">
                        {spaces.map((space) => {
                            const current = path === space.href || path.startsWith(`${space.href}/`);
                            return (
                                <li key={space.id}>
                                    <Link
                                        href={space.href}
                                        aria-current={current ? 'page' : undefined}
                                        className={`block rounded-md px-3 py-2 hover:bg-zinc-200 dark:hover:bg-zinc-800 ${current ? 'bg-zinc-200 font-semibold dark:bg-zinc-800' : ''}`}
                                    >
                                        {space.name}
                                    </Link>
                                </li>
                            );
                        })}
                    </ul>
                </section>
            )}
            <div className="mt-auto flex flex-col gap-2 border-t border-zinc-200 pt-3 dark:border-zinc-700">
                {zoneLink && (
                    // A full page load: the other zone is another deployment (okf/architecture/zones.md).
                    <a
                        href={zoneLink}
                        data-zone-link={zoneOf(props) === 'v3' ? 'n' : 'v3'}
                        className="rounded-md px-3 py-2 hover:bg-zinc-200 dark:hover:bg-zinc-800"
                    >
                        {t(zoneOf(props) === 'v3' ? 'shell.toZoneN' : 'shell.toZoneV3')}
                    </a>
                )}
                <ChangelogLink current={path === CHANGELOG_PATH} newest={newestOf(props)} />
                <ThemeSwitch />
                {user && (
                    <>
                        <span className="px-3 text-sm">{t('shell.signedInAs', { name: user })}</span>
                        <Link
                            href="/logout"
                            method="post"
                            as="button"
                            className="rounded-md px-3 py-2 text-left hover:bg-zinc-200 dark:hover:bg-zinc-800"
                        >
                            {t('shell.logout')}
                        </Link>
                    </>
                )}
            </div>
        </nav>
    );
}

/** "Änderungen" with a dot until the newest version was opened on this device (CHG-05). */
function ChangelogLink({ current, newest }: { current: boolean; newest: string | null }) {
    const dot = !current && unseen(storage(), newest);
    return (
        <Link
            href={CHANGELOG_PATH}
            aria-current={current ? 'page' : undefined}
            className={`flex items-center justify-between rounded-md px-3 py-2 hover:bg-zinc-200 dark:hover:bg-zinc-800 ${current ? 'bg-zinc-200 font-semibold dark:bg-zinc-800' : ''}`}
        >
            <span>{t('shell.changelog')}</span>
            {dot && (
                <span data-changelog-dot className="h-2.5 w-2.5 rounded-full bg-sky-600">
                    <span className="sr-only">{t('shell.changelogNew')}</span>
                </span>
            )}
        </Link>
    );
}

function ThemeSwitch() {
    const [theme, setTheme] = useState<Theme>(() => appliedTheme(document.documentElement));
    const dark = theme === 'dark';

    return (
        <button
            type="button"
            role="switch"
            aria-checked={dark}
            onClick={() => {
                const next: Theme = dark ? 'light' : 'dark';
                storeTheme(storage(), next);
                applyTheme(document.documentElement, next);
                setTheme(next);
            }}
            className="flex items-center justify-between rounded-md px-3 py-2 hover:bg-zinc-200 dark:hover:bg-zinc-800"
        >
            <span>{t('shell.darkMode')}</span>
            <span
                aria-hidden="true"
                className={`relative h-5 w-9 rounded-full transition ${dark ? 'bg-sky-600' : 'bg-zinc-400'}`}
            >
                <span
                    className={`absolute top-0.5 h-4 w-4 rounded-full bg-white transition ${dark ? 'left-4.5' : 'left-0.5'}`}
                />
            </span>
        </button>
    );
}

function ChatColumn({ open, onToggle }: { open: boolean; onToggle: () => void }) {
    return (
        <aside
            aria-label={t('chat.title')}
            className="flex min-h-0 flex-col border-l border-zinc-200 bg-white dark:border-zinc-700 dark:bg-zinc-900"
        >
            <div
                className={`flex items-center border-b border-zinc-200 p-2 dark:border-zinc-700 ${open ? 'justify-between' : 'justify-center'}`}
            >
                {open && <h2 className="px-1 font-semibold">{t('chat.title')}</h2>}
                <button
                    type="button"
                    aria-expanded={open}
                    aria-controls="chat-inhalt"
                    aria-label={open ? t('chat.collapse') : t('chat.expand')}
                    title={open ? t('chat.collapse') : t('chat.expand')}
                    onClick={onToggle}
                    className="rounded px-2 py-1 hover:bg-zinc-100 dark:hover:bg-zinc-800"
                >
                    <span aria-hidden="true">{open ? '»' : '«'}</span>
                </button>
            </div>
            <div id="chat-inhalt" hidden={!open} className="flex-1 overflow-y-auto p-3 text-sm">
                <p className="text-zinc-600 dark:text-zinc-300">{t('chat.empty')}</p>
            </div>
        </aside>
    );
}

function useNarrow() {
    const query = `(max-width: ${NARROW_WIDTH - 1}px)`;
    const [narrow, setNarrow] = useState(() => window.matchMedia(query).matches);
    useEffect(() => {
        const list = window.matchMedia(query);
        const update = () => setNarrow(list.matches);
        list.addEventListener('change', update);
        return () => list.removeEventListener('change', update);
    }, [query]);
    return narrow;
}
