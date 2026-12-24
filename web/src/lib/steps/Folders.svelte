<script lang="ts">
	import StepFrame from '../ui/StepFrame.svelte';
	import FolderRow from './FolderRow.svelte';
	import { folderChecks } from '../folders.svelte';
	import { wizard } from '../wizard.svelte';
	import type { MediaKind } from '../types';

	const a = $derived(wizard.answers!);

	function add(kind: MediaKind) {
		a.folders.push({ kind, host_path: '', read_only: false });
	}

	function remove(i: number) {
		a.folders.splice(i, 1);
	}

	const filled = $derived(a.folders.filter((f) => f.host_path.trim() && !wizard.off.includes(f.kind)));
	const downloadsOk = $derived(!a.downloads_dir.trim() || folderChecks.ok(a.downloads_dir));
	const allChecked = $derived(filled.every((f) => folderChecks.ok(f.host_path)) && downloadsOk);
</script>

<StepFrame
	title="Where does your media live?"
	lead="Point Kobbler at the folders on this computer that hold it. Don't have some yet? Leave them empty and Kobbler makes a folder for them."
	canNext={allChecked}
	onNext={() => wizard.next()}
>
	{#each wizard.kinds as { kind, label, noun } (kind)}
		<div class="kind">
			<h2>{label}</h2>
			{#each a.folders as folder, i (i)}
				{#if folder.kind === kind}
					<FolderRow label="{label} folder" bind:path={folder.host_path} bind:readOnly={folder.read_only} onremove={() => remove(i)} />
				{/if}
			{/each}
			{#if !a.folders.some((f) => f.kind === kind)}
				<p class="muted none">None yet. New {noun} will go in <code>{wizard.defaultFolder(kind)}</code>.</p>
			{/if}
			<button class="btn btn-ghost btn-sm add" type="button" onclick={() => add(kind)}>
				{a.folders.some((f) => f.kind === kind) ? 'Add another folder' : `I have ${noun}`}
			</button>
		</div>
	{/each}

	{#if !wizard.kinds.length}
		<p class="muted">Live TV and IPTV don't need any folders. Add your tuner or provider in Kobbler's settings once it's running.</p>
	{/if}

	{#if a.setup === 'all-in-one'}
		<div class="kind">
			<h2>Downloads in progress</h2>
			<p class="muted">Where unfinished downloads wait before they're added to your library. Leave it empty to use <code>{wizard.dir}/downloads</code>.</p>
			<FolderRow label="Downloads folder" bind:path={a.downloads_dir} showReadOnly={false} />
		</div>
	{/if}

	{#if !allChecked && filled.length}
		<p class="muted">Each folder needs a successful check before you carry on.</p>
	{/if}
</StepFrame>

<style>
	.kind {
		display: flex;
		flex-direction: column;
		gap: var(--s3);
		padding: var(--s4);
		border-radius: var(--r3);
		background: var(--elev1);
		border: 1px solid var(--line-soft);
	}
	h2 {
		font-size: var(--fs-lg);
	}
	.none {
		font-size: var(--fs-sm);
	}
	.add {
		align-self: flex-start;
	}
	code {
		overflow-wrap: anywhere;
	}
</style>
