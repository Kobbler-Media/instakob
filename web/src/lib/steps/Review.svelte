<script lang="ts">
	import StepFrame from '../ui/StepFrame.svelte';
	import { toasts } from '@koblibs/ui';
	import { SECTIONS } from '../sections';
	import { wizard } from '../wizard.svelte';
	import { kobblerUrl } from '../address';
	import { pickedExtras } from '../kobload-extras';

	const a = $derived(wizard.finalAnswers());
	const using = $derived(SECTIONS.filter((s) => !wizard.off.includes(s.id)).map((s) => s.label));
	const extras = $derived(pickedExtras(a));
	let busy = $state(false);

	async function go() {
		busy = true;
		try {
			await wizard.launch();
		} catch (e) {
			toasts.error(e instanceof Error ? e.message : String(e));
		} finally {
			busy = false;
		}
	}

	const accel = { none: 'Processor', dri: 'Intel / AMD graphics', nvidia: 'NVIDIA graphics' };
</script>

<StepFrame
	title={wizard.installed ? 'Apply your changes' : 'Ready to set up'}
	lead={wizard.installed
		? 'Kobbler restarts only the parts that changed. Your library and settings stay as they are.'
		: "Setup downloads Kobbler (about 2 GB the first time) and starts it. Keep this page open; it'll tell you when it's done."}
	nextLabel={wizard.installed ? 'Apply' : 'Set up Kobbler'}
	{busy}
	onNext={go}
>
	<dl>
		<dt>Running here</dt>
		<dd>{a.setup === 'all-in-one' ? 'Kobbler and Kobload' : 'Kobbler only'}</dd>
		<dt>Signing in as</dt>
		<dd>{a.admin.email}</dd>
		<dt>Using it for</dt>
		<dd>{using.join(', ')}</dd>
		{#each wizard.kinds as { kind, label } (kind)}
			<dt>{label} folder</dt>
			<dd>
				{#each a.folders.filter((f) => f.kind === kind) as f (f.host_path)}
					<code>{f.host_path}</code>{f.read_only ? ' (read-only)' : ''}<br />
				{/each}
			</dd>
		{/each}
		{#if a.setup === 'all-in-one'}
			<dt>Downloads</dt>
			<dd><code>{a.downloads_dir || `${wizard.dir}/downloads`}</code></dd>
			{#if extras.length}
				<dt>Also for Kobload</dt>
				<dd>{extras.map((e) => e.label).join(', ')}</dd>
			{/if}
		{/if}
		<dt>Video conversion</dt>
		<dd>{accel[a.hw_accel]}</dd>
		<dt>Address</dt>
		<dd>{kobblerUrl(a)}</dd>
		<dt>Installed in</dt>
		<dd><code>{wizard.dir}</code></dd>
	</dl>
</StepFrame>

<style>
	dl {
		display: grid;
		grid-template-columns: max-content 1fr;
		gap: var(--s3) var(--s5);
		margin: 0;
		padding: var(--s4);
		border-radius: var(--r3);
		background: var(--elev1);
		border: 1px solid var(--line-soft);
	}
	dt {
		color: var(--text-lo);
		font-size: var(--fs-sm);
	}
	dd {
		margin: 0;
		overflow-wrap: anywhere;
	}
	@media (max-width: 560px) {
		dl {
			grid-template-columns: 1fr;
			gap: 2px;
		}
		dd {
			margin-bottom: var(--s3);
		}
	}
</style>
