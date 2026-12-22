<script lang="ts">
	import type { Snippet } from 'svelte';

	let {
		selected,
		title,
		detail,
		disabled = false,
		onselect,
		children
	}: {
		selected: boolean;
		title: string;
		detail?: string;
		disabled?: boolean;
		onselect: () => void;
		children?: Snippet;
	} = $props();
</script>

<button class={['choice', { selected }]} type="button" role="radio" aria-checked={selected} {disabled} onclick={onselect}>
	<span class="mark" aria-hidden="true"></span>
	<span class="text">
		<strong>{title}</strong>
		{#if detail}<span class="detail">{detail}</span>{/if}
		{#if children}{@render children()}{/if}
	</span>
</button>

<style>
	.choice {
		display: flex;
		gap: var(--s3);
		align-items: flex-start;
		width: 100%;
		padding: var(--s4);
		text-align: left;
		border-radius: var(--r3);
		background: var(--elev1);
		border: 1px solid var(--line-soft);
		transition:
			border-color 0.15s,
			background 0.15s;
	}
	.choice:hover:not(:disabled) {
		border-color: var(--line);
		background: var(--elev2);
	}
	.choice.selected {
		border-color: var(--action);
		background: color-mix(in srgb, var(--action) 8%, var(--elev1));
	}
	.choice:disabled {
		opacity: 0.55;
		cursor: default;
	}
	.mark {
		flex: none;
		width: 20px;
		height: 20px;
		margin-top: 2px;
		border-radius: 50%;
		border: 2px solid var(--line);
	}
	.selected .mark {
		border-color: var(--action);
		background: radial-gradient(circle, var(--action) 0 5px, transparent 6px);
	}
	.text {
		display: flex;
		flex-direction: column;
		gap: 4px;
	}
	strong {
		font-size: var(--fs-lg);
		font-weight: 600;
	}
	.detail {
		color: var(--text-lo);
		font-size: var(--fs-sm);
	}
</style>
