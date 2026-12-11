// The chat's mentions (CHT-05) over the registry's commands: whom one may mention in a space, one's own
// mentions and marking one read.
import { command } from '../http/command';
import { parsePeople, type Person } from './chatInput';
import { parseMessage, type ChatMessage } from './chatTimeline';

/** One mention of the signed-in person, as `chat.mentions.index` lists it. */
export interface Mention {
    id: number;
    spaceId: number;
    space: string;
    message: ChatMessage;
    read: boolean;
}

/** The mentions from the server's answer; entries of the wrong shape are left out. */
export function parseMentions(value: unknown): Mention[] {
    if (!Array.isArray(value)) return [];
    return value.flatMap((item: unknown) => {
        const raw = (item ?? {}) as {
            id?: unknown;
            space_id?: unknown;
            space?: unknown;
            message?: unknown;
            read?: unknown;
        };
        const message = parseMessage(raw.message);
        if (!Number.isSafeInteger(raw.id) || !Number.isSafeInteger(raw.space_id) || message === null) return [];
        return [
            {
                id: raw.id as number,
                spaceId: raw.space_id as number,
                space: typeof raw.space === 'string' ? raw.space : '',
                message,
                read: raw.read === true,
            },
        ];
    });
}

/** How many mentions are not read yet. */
export function unread(mentions: Mention[]): number {
    return mentions.filter((mention) => !mention.read).length;
}

/** Marks one mention read in the list shown. */
export function markedRead(mentions: Mention[], id: number): Mention[] {
    return mentions.map((mention) => (mention.id === id ? { ...mention, read: true } : mention));
}

export async function loadMembers(spaceId: number): Promise<Person[]> {
    return parsePeople(await command('GET', `/api/spaces/${spaceId}/chat/members`));
}

export async function loadMentions(): Promise<Mention[]> {
    return parseMentions(await command('GET', '/api/chat/mentions'));
}

export async function markRead(id: number): Promise<void> {
    await command('POST', `/api/chat/mentions/${id}/read`);
}
