import { describe, expect, it } from 'vitest';
import { mounts } from './mounts';
import type { InstallState } from './types';

describe('mounts', () => {
	it('numbers a second folder of the same kind', () => {
		const st = {
			folders: [
				{ kind: 'movies', host_path: '/a', read_only: false },
				{ kind: 'tv', host_path: '/b', read_only: false },
				{ kind: 'movies', host_path: '/c', read_only: false }
			]
		} as InstallState;
		expect(mounts(st).map(([, t]) => t)).toEqual(['/media/movies', '/media/tv', '/media/movies-2']);
	});
});
