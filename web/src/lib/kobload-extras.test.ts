import { expect, it } from 'vitest';
import { expectedServices, pickedExtras } from './kobload-extras';

const extras = { browser_checks: true, usenet: false, torrents: true };

it.each([
	['all-in-one', ['browser_checks', 'torrents'], 10],
	['media-only', [], 5]
] as const)('%s runs what was picked', (setup, ids, services) => {
	const state = { setup, kobload_extras: extras };
	expect(pickedExtras(state).map((e) => e.id)).toEqual(ids);
	expect(expectedServices(state)).toBe(services);
});
