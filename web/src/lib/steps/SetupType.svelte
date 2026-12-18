<script lang="ts">
	import StepFrame from '../ui/StepFrame.svelte';
	import ChoiceCard from '../ui/ChoiceCard.svelte';
	import { wizard } from '../wizard.svelte';

	const a = $derived(wizard.answers!);
</script>

<StepFrame
	title="What should this computer run?"
	lead="Kobbler plays and organises your library. Kobload is the part that finds and downloads new things when you ask for them."
	onNext={() => wizard.next()}
>
	<div class="choices" role="radiogroup" aria-label="Setup type">
		<ChoiceCard
			selected={a.setup === 'all-in-one'}
			title="Everything on this computer"
			detail="Kobbler and Kobload together. The right choice for most homes."
			onselect={() => (a.setup = 'all-in-one')}
		/>
		<ChoiceCard
			selected={a.setup === 'media-only'}
			title="Just serve my own files"
			detail="Kobbler only. You add files yourself, and asking for new films or shows stays switched off. File names are matched by Kobbler's simpler built-in parser. You can add Kobload later by running this again."
			onselect={() => (a.setup = 'media-only')}
		/>
	</div>
	<p class="muted later">Running downloads on a different computer is coming in a later version of this installer.</p>
</StepFrame>

<style>
	.choices {
		display: flex;
		flex-direction: column;
		gap: var(--s3);
	}
	.later {
		font-size: var(--fs-sm);
	}
</style>
