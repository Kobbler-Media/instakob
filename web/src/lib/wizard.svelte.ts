import { get, post } from './api';
import { foldersToMount, initiallyOff, KINDS, sameSections } from './sections';
import type { HostReport, InstallState, MediaKind, Section, Session } from './types';

export const STEPS = [
	{ id: 'welcome', title: 'Check this computer' },
	{ id: 'setup', title: "What we're setting up" },
	{ id: 'account', title: 'Your account' },
	{ id: 'sections', title: "What you'll use" },
	{ id: 'folders', title: 'Your media' },
	{ id: 'extras', title: 'Extras' },
	{ id: 'review', title: 'Ready to go' }
] as const;

export type StepId = (typeof STEPS)[number]['id'];
export type View = StepId | 'launch' | 'done' | 'overview' | 'removed';

class Wizard {
	session = $state<Session | null>(null);
	host = $state<HostReport | null>(null);
	answers = $state<InstallState | null>(null);
	/** The sections switched off for everyone. */
	off = $state<Section[]>([]);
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
		this.off = initiallyOff(this.session.disabled_sections, this.installed);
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

	get kinds() {
		return KINDS.filter((k) => !this.off.includes(k.kind));
	}

	toggle(id: Section) {
		this.off = this.off.includes(id) ? this.off.filter((o) => o !== id) : [...this.off, id];
	}

	defaultFolder(kind: MediaKind): string {
		return `${this.dir}/media/${kind}`;
	}

	finalAnswers(): InstallState {
		const a = $state.snapshot(this.answers) as InstallState;
		return { ...a, folders: foldersToMount(a.folders, this.off, this.installed, (kind) => this.defaultFolder(kind)) };
	}

	/** Null leaves the setting as it is: Kobbler's Settings page may have the last word. */
	private get changedSections(): Section[] | null {
		const saved = this.session?.disabled_sections ?? (this.installed ? [] : null);
		return saved && sameSections(saved, this.off) ? null : $state.snapshot(this.off);
	}

	async launch() {
		await post('/api/launch', {
			state: this.finalAnswers(),
			disabled_sections: this.changedSections,
			admin_password: this.installed ? null : this.password
		});
		this.view = 'launch';
	}
}

export const wizard = new Wizard();
