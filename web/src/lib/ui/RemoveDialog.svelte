<script lang="ts">
	import { Modal } from '@koblibs/ui';
	import { uninstall } from '../uninstall.svelte';

	let { onClose }: { onClose: () => void } = $props();

	let deleteData = $state(false);
	let busy = $state(false);
	let error = $state('');

	async function confirm() {
		busy = true;
		error = '';
		try {
			await uninstall(deleteData);
		} catch (e) {
			error = e instanceof Error ? e.message : "Couldn't remove Kobbler.";
			busy = false;
		}
	}
</script>

<Modal title="Remove Kobbler" onClose={busy ? () => {} : onClose} width="480px">
	<div class="body">
		<p>This stops Kobbler and removes its containers. Your media folders and downloads are never touched.</p>
		<label class="check">
			<input type="checkbox" bind:checked={deleteData} disabled={busy} />
			<span>
				<strong>Also delete the library and settings</strong>
				<span class="muted">Accounts, watch history, metadata, search index and setup's own files. This can't be undone.</span>
			</span>
		</label>
		{#if error}<p class="err" role="alert">{error}</p>{/if}
	</div>
	{#snippet footer()}
		<button class="btn btn-quiet" type="button" onclick={onClose} disabled={busy}>Cancel</button>
		<button class="btn btn-danger" type="button" onclick={confirm} disabled={busy}>
			{busy ? 'Removing…' : deleteData ? 'Remove everything' : 'Remove containers'}
		</button>
	{/snippet}
</Modal>

<style>
	.body {
		display: flex;
		flex-direction: column;
		gap: var(--s4);
		color: var(--text-md);
		line-height: 1.55;
	}
	.check {
		display: flex;
		gap: var(--s3);
		align-items: flex-start;
	}
	.check input {
		margin-top: 4px;
	}
	.check > span {
		display: flex;
		flex-direction: column;
		gap: 2px;
	}
	.check .muted {
		font-size: var(--fs-sm);
	}
	.err {
		color: var(--err);
	}
</style>
