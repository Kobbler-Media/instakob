import type { Tone } from '@koblibs/ui';
import type { ServiceStatus } from './types';

const NAMES: Record<string, string> = {
	nats: 'Messaging',
	meilisearch: 'Search',
	db: 'Kobbler database',
	api: 'Kobbler',
	web: 'Kobbler website',
	'kobload-db': 'Kobload database',
	'kobload-api': 'Kobload',
	'kobload-web': 'Kobload website',
	'kobload-usenet': 'Usenet',
	'kobload-torrent': 'Torrents',
	byparr: 'Browser checks',
	'byparr-updater': 'Browser check updates'
};

export function serviceName(s: ServiceStatus): string {
	return NAMES[s.Service] ?? s.Service;
}

export function serviceTone(s: ServiceStatus): { tone: Tone; label: string } {
	if (s.State === 'running' && (s.Health === '' || s.Health === 'healthy')) return { tone: 'ok', label: 'Running' };
	if (s.State === 'running' && s.Health === 'starting') return { tone: 'busy', label: 'Starting' };
	if (s.Health === 'unhealthy') return { tone: 'bad', label: 'Unhealthy' };
	if (s.State === 'exited' || s.State === 'dead') return { tone: 'bad', label: 'Stopped' };
	return { tone: 'quiet', label: s.State || 'Waiting' };
}
