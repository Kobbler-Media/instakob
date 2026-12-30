export type Setup = 'all-in-one' | 'media-only';
export type MediaKind = 'movies' | 'tv' | 'sports' | 'books' | 'audiobooks';
/** The ids Kobbler's `disabled_sections` setting takes. */
export type Section = MediaKind | 'livetv' | 'iptv';
export type HwAccel = 'none' | 'dri' | 'nvidia';

export interface Folder {
	kind: MediaKind;
	host_path: string;
	read_only: boolean;
}

export interface Ports {
	web: number;
	api: number;
	kobo_proxy: number;
	kobload_web: number;
	kobload_api: number;
}

export interface KobloadExtras {
	browser_checks: boolean;
	usenet: boolean;
	torrents: boolean;
}

export interface InstallState {
	setup: Setup;
	admin: { name: string; email: string };
	folders: Folder[];
	downloads_dir: string;
	hw_accel: HwAccel;
	kobload_extras: KobloadExtras;
	ports: Ports;
	images: { registry: string; kobbler_tag: string; kobload_tag: string };
	timezone: string;
	host_ip: string;
	address: string;
	launched: boolean;
}

export interface Session {
	dir: string;
	version: string;
	state: InstallState | null;
	defaults: InstallState;
	/** From Kobbler's own settings; null while they have never said. */
	disabled_sections: Section[] | null;
}

export interface HostReport {
	docker_version: string;
	compose_version: string;
	os: string;
	cpus: number;
	memory_bytes: number;
	disk_free_bytes: number | null;
	host_ip: string;
	nvidia: boolean;
	dri: boolean;
	ports_in_use: number[];
	blockers: string[];
	warnings: string[];
	suggested_ports: Ports;
}

export interface FolderCheck {
	ok: boolean;
	entries: number;
	sample: string[];
	writable: boolean;
	error: string | null;
}

export interface ServiceStatus {
	Service: string;
	State: string;
	Health: string;
	ExitCode: number;
}

export type Phase = 'prepare' | 'pull' | 'start' | 'wait';

export type LaunchEvent =
	| { type: 'phase'; phase: Phase }
	| { type: 'line'; text: string }
	| { type: 'services'; services: ServiceStatus[] }
	| { type: 'done' }
	| { type: 'failed'; message: string; logs: string };

export interface Overview {
	state: InstallState | null;
	services: ServiceStatus[];
	services_error: string | null;
	urls: { kobbler: string; player: string; kobload: string | null };
}
