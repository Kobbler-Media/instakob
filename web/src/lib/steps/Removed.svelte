<script lang="ts">
	import { wizard } from '../wizard.svelte';
	import { removal } from '../uninstall.svelte';
</script>

<section class="removed">
	<h1>{removal.deletedData ? 'Kobbler is removed' : 'Kobbler is stopped'}</h1>
	{#if removal.deletedData}
		<p>
			The containers, databases, settings and setup's own files are gone. Your media and downloads are still where they
			were, including any inside <code>{wizard.dir}</code>.
		</p>
		<p class="muted">Delete that folder yourself if you don't need what's left in it.</p>
	{:else}
		<p>
			The containers are removed. Your library, accounts and settings are kept in <code>{wizard.dir}</code> and Docker's
			volumes, so running <code>{wizard.dir}/instakob</code> again brings it all back.
		</p>
	{/if}
	{#if removal.exiting}<p class="muted">Setup has closed too. You can close this tab.</p>{/if}
</section>

<style>
	.removed {
		display: flex;
		flex-direction: column;
		gap: var(--s4);
	}
	h1 {
		font-size: var(--fs-2xl);
	}
	code {
		overflow-wrap: anywhere;
	}
</style>
