import { describe, expect, it } from 'vitest';
import { foldersToMount, initiallyOff, sameSections } from './sections';
import type { Folder, MediaKind } from './types';

const folder = (kind: MediaKind, host_path: string): Folder => ({ kind, host_path, read_only: false });
const made = (kind: MediaKind) => `/k/media/${kind}`;

describe('initiallyOff', () => {
	it('starts a new install with movies and TV', () => {
		expect(initiallyOff(null, false)).toEqual(['sports', 'livetv', 'iptv', 'audiobooks', 'books']);
	});
	it('leaves an install that never chose with everything', () => {
		expect(initiallyOff(null, true)).toEqual([]);
	});
	it("goes by Kobbler's settings when they say", () => {
		expect(initiallyOff(['movies'], true)).toEqual(['movies']);
		expect(initiallyOff([], false)).toEqual([]);
	});
});

describe('foldersToMount', () => {
	it.each([
		['makes folders only for what is in use', [], ['tv', 'sports', 'audiobooks'], false, ['/k/media/movies', '/k/media/books']],
		['keeps the folders given', [folder('movies', ' /films ')], ['tv', 'sports', 'audiobooks', 'books'], false, ['/films']],
		['drops a folder typed for something then unticked', [folder('tv', '/tv')], ['tv', 'sports', 'audiobooks', 'books'], false, ['/k/media/movies']],
		['keeps the folders of an installed kind that is switched off', [folder('tv', '/tv')], ['tv', 'sports', 'audiobooks', 'books'], true, ['/tv', '/k/media/movies']]
	] as const)('%s', (_, folders, off, installed, paths) => {
		expect(foldersToMount([...folders], [...off], installed, made).map((f) => f.host_path)).toEqual(paths);
	});
});

it('compares choices whatever order they were made in', () => {
	expect(sameSections(['tv', 'books'], ['books', 'tv'])).toBe(true);
	expect(sameSections(['tv'], ['books'])).toBe(false);
	expect(sameSections(['tv'], ['tv', 'books'])).toBe(false);
});
