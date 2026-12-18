<script lang="ts">
	import type { Tone } from '@koblibs/ui';
	import { StatusPill } from '@koblibs/ui';

	let { label, value, tone, note }: { label: string; value: string; tone: Tone; note?: string } = $props();
</script>

<div class="fact">
	<span class="label">{label}</span>
	<span class="value">{value}</span>
	<StatusPill label={note ?? (tone === 'ok' ? 'Good' : tone === 'bad' ? 'Problem' : 'Note')} {tone} />
</div>

<style>
	.fact {
		display: grid;
		grid-template-columns: clamp(110px, 30%, 240px) 1fr auto;
		align-items: center;
		gap: var(--s3);
		padding: var(--s3) var(--s4);
		border-bottom: 1px solid var(--line-soft);
	}
	.fact:last-child {
		border-bottom: 0;
	}
	.label {
		color: var(--text-lo);
		font-size: var(--fs-sm);
	}
	.value {
		font-weight: 600;
		overflow-wrap: anywhere;
	}
</style>
