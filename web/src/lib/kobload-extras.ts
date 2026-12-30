import type { InstallState, KobloadExtras } from './types';

export const EXTRAS: { id: keyof KobloadExtras; label: string; detail: string; after?: string }[] = [
	{
		id: 'browser_checks',
		label: 'Get past browser checks',
		detail: 'Some torrent sites, 1337x among them, only answer a real browser. This runs one for them. Takes 3.6 GB of disk space.'
	},
	{
		id: 'usenet',
		label: 'Usenet without SABnzbd',
		detail: 'Plays usenet releases straight away and downloads them too. Needs an account with a usenet provider.',
		after: 'Add your usenet provider in its settings, under How we download.'
	},
	{
		id: 'torrents',
		label: 'Torrents without a debrid service',
		detail: 'Plays and downloads public torrents, only ever through a VPN. Needs a VPN that gives you a WireGuard file.',
		after: "Add your VPN's WireGuard file in its settings, under How we download. Until then no public torrent is touched."
	}
];

type Picked = Pick<InstallState, 'setup' | 'kobload_extras'>;

/** None without Kobload, whatever was picked before. */
export const pickedExtras = (s: Picked) => (s.setup === 'all-in-one' ? EXTRAS.filter((e) => s.kobload_extras[e.id]) : []);

export const expectedServices = (s: Picked) => (s.setup === 'all-in-one' ? 8 : 5) + pickedExtras(s).length;
