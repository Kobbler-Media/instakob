import { get, post } from './api';
import type { Folder, HostReport, InstallState, MediaKind, Session } from './types';

export const STEPS = [
	{ id: 'welcome', title: 'Check this computer' },
	{ id: 'setup', title: "What we're setting up" },
	{ id: 'account', title: 'Your account' },
	{ id: 'folders', title: 'Your media' },
	{ id: 'extras', title: 'Extras' },
	{ id: 'review', title: 'Ready to go' }
] as const;

export type StepId = (typeof STEPS)[number]['id'];
export type View = StepId | 'launch' | 'done' | 'overview' | 'removed';

export const KINDS: { kind: MediaKind; label: string; noun: string }[] = [
	{ kind: 'movies', label: 'Movies', noun: 'movies' },
	{ kind: 'tv', label: 'TV shows', noun: 'TV shows' },
	{ kind: 'books', label: 'Books', noun: 'books' },
	{ kind: 'audiobooks', label: 'Audiobooks', noun: 'audiobooks' }
];

class Wizard {
	session = $state<Session | null>(null);
	host = $state<HostReport | null>(null);
	answers = $state<InstallState | null>(null);
	password = $state('');
	view = $state<View>('welcome');
	/** Furthest step reached, so the rail only lets people jump back, not skip ahead. */
	reached = $state(0);

	get dir(): string {
		return this.session?.dir ?? '';
	}

	get installed(): boolean {
		return this.session?.state?.launched ?? false;
	}

	/** `keepView` refreshes what's installed without leaving the current screen. */
	async load(keepView = false) {
		this.session = await get<Session>('/api/session');
		const base = this.session.state ?? this.session.defaults;
		this.answers = $state.snapshot(base) as InstallState;
		if (!this.session.state) {
			this.answers.timezone = Intl.DateTimeFormat().resolvedOptions().timeZone || base.timezone;
		}
		if (this.installed) this.reached = STEPS.length - 1;
		if (!keepView) this.view = this.installed ? 'overview' : 'welcome';
	}

	async probeHost() {
		this.host = null;
		this.host = await get<HostReport>('/api/host');
		if (this.answers && !this.installed) {
			this.answers.ports = this.host.suggested_ports;
			if (!this.answers.host_ip) this.answers.host_ip = this.host.host_ip;
		}
	}

	go(view: View) {
		const i = STEPS.findIndex((s) => s.id === view);
		if (i > this.reached) this.reached = i;
		this.view = view;
		scrollTo({ top: 0 });
	}

	next() {
		const i = STEPS.findIndex((s) => s.id === this.view);
		if (i >= 0 && i < STEPS.length - 1) this.go(STEPS[i + 1].id);
	}

	back() {
		const i = STEPS.findIndex((s) => s.id === this.view);
		if (i > 0) this.go(STEPS[i - 1].id);
	}

	defaultFolder(kind: MediaKind): string {
		return `${this.dir}/media/${kind}`;
	}

	/** What gets launched: kinds with no folder of their own get one inside the install dir. */
	finalAnswers(): InstallState {
		const a = $state.snapshot(this.answers) as InstallState;
		const folders: Folder[] = a.folders
			.map((f) => ({ ...f, host_path: f.host_path.trim() }))
			.filter((f) => f.host_path);
		for (const { kind } of KINDS) {
			if (!folders.some((f) => f.kind === kind)) {
				folders.push({ kind, host_path: this.defaultFolder(kind), read_only: false });
			}
		}
		return { ...a, folders };
	}

	async launch() {
		await post('/api/launch', {
			state: this.finalAnswers(),
			admin_password: this.installed ? null : this.password
		});
		this.view = 'launch';
	}
}

export const wizard = new Wizard();
