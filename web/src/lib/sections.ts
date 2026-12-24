import type { Folder, MediaKind, Section } from './types';

export const SECTIONS: { id: Section; label: string; detail: string }[] = [
	{ id: 'movies', label: 'Movies', detail: 'Your films, with artwork and where you left off.' },
	{ id: 'tv', label: 'TV shows', detail: "Series, seasons and what's next to watch." },
	{ id: 'sports', label: 'Sports', detail: 'Recorded and downloaded events, sorted by league.' },
	{ id: 'livetv', label: 'Live TV', detail: 'Channels from an aerial, through a network tuner such as an HDHomeRun.' },
	{ id: 'iptv', label: 'IPTV', detail: 'Channels from a provider or playlist you already have.' },
	{ id: 'audiobooks', label: 'Audiobooks', detail: 'Listen anywhere and keep your place.' },
	{ id: 'books', label: 'Books', detail: 'Read in the browser and apps, or send them to an e-reader.' }
];

export const KINDS: { kind: MediaKind; label: string; noun: string }[] = [
	{ kind: 'movies', label: 'Movies', noun: 'movies' },
	{ kind: 'tv', label: 'TV shows', noun: 'TV shows' },
	{ kind: 'sports', label: 'Sports', noun: 'sports' },
	{ kind: 'audiobooks', label: 'Audiobooks', noun: 'audiobooks' },
	{ kind: 'books', label: 'Books', noun: 'books' }
];

const FIRST_PICKS: Section[] = ['movies', 'tv'];

/** What starts switched off: what Kobbler's own settings say, or most of it on a new install. */
export function initiallyOff(saved: Section[] | null, installed: boolean): Section[] {
	if (saved) return saved;
	return installed ? [] : SECTIONS.map((s) => s.id).filter((id) => !FIRST_PICKS.includes(id));
}

export const sameSections = (a: Section[], b: Section[]) => a.length === b.length && a.every((id) => b.includes(id));

/** Every kind in use gets a folder, its own or one inside the install dir. An installed kind that
 *  is switched off keeps its folders, so switching it back on finds the library again. */
export function foldersToMount(
	folders: Folder[],
	off: Section[],
	installed: boolean,
	defaultFolder: (kind: MediaKind) => string
): Folder[] {
	const mounted = folders
		.map((f) => ({ ...f, host_path: f.host_path.trim() }))
		.filter((f) => f.host_path && (installed || !off.includes(f.kind)));
	const made = KINDS.filter(({ kind }) => !off.includes(kind) && !mounted.some((f) => f.kind === kind));
	return [...mounted, ...made.map(({ kind }) => ({ kind, host_path: defaultFolder(kind), read_only: false }))];
}
