<script lang="ts">
	import { Switch } from '@koblibs/ui';
	import { folderChecks } from '../folders.svelte';

	let {
		path = $bindable(),
		readOnly = $bindable(),
		label,
		showReadOnly = true,
		onremove
	}: { path: string; readOnly?: boolean; label: string; showReadOnly?: boolean; onremove?: () => void } = $props();

	const result = $derived(folderChecks.results[path.trim()]);
</script>

<div class="row">
	<div class="line">
		<input
			class="input"
			aria-label={label}
			placeholder="/path/to/folder"
			bind:value={path}
			onblur={() => folderChecks.check(path)}
			onkeydown={(e) => e.key === 'Enter' && folderChecks.check(path)}
		/>
		<button class="btn btn-quiet btn-sm" type="button" disabled={!path.trim()} onclick={() => folderChecks.recheck(path)}>Check</button>
		{#if onremove}
			<button class="btn btn-ghost btn-sm" type="button" onclick={onremove} aria-label="Remove {label}">Remove</button>
		{/if}
	</div>
	{#if result === 'checking'}
		<p class="note" role="status">Checking…</p>
	{:else if result && !result.ok}
		<p class="note err" role="alert">{result.error}</p>
	{:else if result}
		<p class="note ok">
			Found it{result.entries ? `: ${result.entries} item${result.entries === 1 ? '' : 's'}` : ', empty for now'}{result.sample.length
				? ` (${result.sample.slice(0, 3).join(', ')}${result.entries > 3 ? ', …' : ''})`
				: ''}.
			{#if !result.writable && !readOnly}
				<span class="warn">It can't be written to, so downloads and artwork can't be saved there. Fix the folder's permissions or make it read-only.</span>
			{/if}
		</p>
	{/if}
	{#if showReadOnly && readOnly !== undefined}
		<label class="ro">
			<Switch checked={readOnly} label="Read-only" onchange={(v) => (readOnly = v)} />
			<span>Read-only <small>Kobbler won't add downloads, artwork or subtitles here.</small></span>
		</label>
	{/if}
</div>

<style>
	.row {
		display: flex;
		flex-direction: column;
		gap: 6px;
	}
	.line {
		display: flex;
		gap: var(--s2);
		align-items: center;
	}
	.note {
		font-size: var(--fs-sm);
		color: var(--text-md);
	}
	.ok {
		color: var(--ok);
	}
	.err {
		color: var(--err);
	}
	.warn {
		display: block;
		color: var(--warn);
	}
	.ro {
		display: flex;
		align-items: center;
		gap: var(--s3);
		font-size: var(--fs-sm);
	}
	small {
		color: var(--text-lo);
	}
</style>
