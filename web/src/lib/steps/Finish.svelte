<script lang="ts">
	import { post } from '../api';
	import { wizard } from '../wizard.svelte';

	let closed = $state(false);

	async function close() {
		await post('/api/finish').catch(() => null);
		closed = true;
	}
</script>

{#if closed}
	<p class="closed" role="status">
		Setup has closed. To change something later, run <code>{wizard.dir}/instakob</code> on this computer.
	</p>
{:else}
	<div class="finish">
		<p class="muted">Run <code>{wizard.dir}/instakob</code> any time to change settings or fix problems.</p>
		<button class="btn btn-quiet" type="button" onclick={close}>Close setup</button>
	</div>
{/if}

<style>
	.finish {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		justify-content: space-between;
		gap: var(--s3);
		padding-top: var(--s4);
		border-top: 1px solid var(--line-soft);
	}
	.closed {
		padding: var(--s4);
		border-radius: var(--r3);
		background: var(--elev1);
	}
	code {
		overflow-wrap: anywhere;
	}
</style>
