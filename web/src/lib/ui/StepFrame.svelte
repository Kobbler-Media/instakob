<script lang="ts">
	import type { Snippet } from 'svelte';
	import { wizard } from '../wizard.svelte';

	let {
		title,
		lead,
		nextLabel = 'Continue',
		canNext = true,
		busy = false,
		onNext,
		showBack = true,
		children
	}: {
		title: string;
		lead?: string;
		nextLabel?: string;
		canNext?: boolean;
		busy?: boolean;
		onNext?: () => unknown;
		showBack?: boolean;
		children: Snippet;
	} = $props();
</script>

<section class="frame" aria-labelledby="step-title">
	<header>
		<h1 id="step-title">{title}</h1>
		{#if lead}<p class="lead">{lead}</p>{/if}
	</header>
	<div class="body">{@render children()}</div>
	{#if onNext}
		<footer>
			{#if showBack}
				<button class="btn btn-quiet" type="button" onclick={() => wizard.back()}>Back</button>
			{/if}
			<span class="grow"></span>
			<button class="btn btn-primary" type="button" disabled={!canNext || busy} onclick={onNext}>{nextLabel}</button>
		</footer>
	{/if}
</section>

<style>
	.frame {
		display: flex;
		flex-direction: column;
		gap: var(--s5);
	}
	h1 {
		font-size: var(--fs-2xl);
	}
	.lead {
		margin-top: var(--s2);
		color: var(--text-md);
		max-width: 62ch;
	}
	.body {
		display: flex;
		flex-direction: column;
		gap: var(--s4);
	}
	footer {
		display: flex;
		gap: var(--s3);
		padding-top: var(--s4);
		border-top: 1px solid var(--line-soft);
	}
	.grow {
		flex: 1;
	}
</style>
