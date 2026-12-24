<script lang="ts">
	import StepFrame from '../ui/StepFrame.svelte';
	import ChoiceCard from '../ui/ChoiceCard.svelte';
	import { SECTIONS } from '../sections';
	import { wizard } from '../wizard.svelte';
</script>

<StepFrame
	title="What do you want to use Kobbler for?"
	lead="Kobbler only shows what you pick here. You can turn the rest on later, in its settings or by running setup again."
	canNext={wizard.off.length < SECTIONS.length}
	onNext={() => wizard.next()}
>
	<div class="choices" role="group" aria-label="What to use">
		{#each SECTIONS as s (s.id)}
			<ChoiceCard multiple selected={!wizard.off.includes(s.id)} title={s.label} detail={s.detail} onselect={() => wizard.toggle(s.id)} />
		{/each}
	</div>
	{#if wizard.off.length === SECTIONS.length}
		<p class="muted">Pick at least one to carry on.</p>
	{/if}
</StepFrame>

<style>
	.choices {
		display: grid;
		grid-template-columns: repeat(auto-fit, minmax(min(100%, 280px), 1fr));
		gap: var(--s3);
	}
</style>
