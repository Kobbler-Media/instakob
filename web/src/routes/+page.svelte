<script lang="ts">
	import { onMount } from 'svelte';
	import { asset } from '$app/paths';
	import { takeToken } from '../lib/api';
	import { STEPS, wizard } from '../lib/wizard.svelte';
	import Welcome from '../lib/steps/Welcome.svelte';
	import SetupType from '../lib/steps/SetupType.svelte';
	import Account from '../lib/steps/Account.svelte';
	import Sections from '../lib/steps/Sections.svelte';
	import Folders from '../lib/steps/Folders.svelte';
	import Extras from '../lib/steps/Extras.svelte';
	import Review from '../lib/steps/Review.svelte';
	import Launch from '../lib/steps/Launch.svelte';
	import Done from '../lib/steps/Done.svelte';
	import Overview from '../lib/steps/Overview.svelte';
	import Removed from '../lib/steps/Removed.svelte';

	let problem = $state('');

	onMount(async () => {
		if (!takeToken()) {
			problem = 'Open the link printed in your terminal to start setup. It includes a key that keeps others out.';
			return;
		}
		try {
			await wizard.load();
		} catch (e) {
			problem = e instanceof Error ? e.message : String(e);
		}
	});

	const stepIndex = $derived(STEPS.findIndex((s) => s.id === wizard.view));
	const inSteps = $derived(stepIndex >= 0);
</script>

<svelte:head><title>Set up Kobbler</title></svelte:head>

<div class="shell">
	<header class="top">
		<img src={asset('brand.png')} alt="" width="36" height="36" />
		<span class="name">kobbler <span class="muted">setup</span></span>
		{#if wizard.installed && wizard.view !== 'overview' && wizard.view !== 'removed'}
			<button class="btn btn-ghost btn-sm" type="button" onclick={() => (wizard.view = 'overview')}>Overview</button>
		{/if}
	</header>

	<div class={['layout', { 'with-rail': inSteps }]}>
		{#if inSteps}
			<nav class="rail" aria-label="Setup steps">
				<p class="count muted">Step {stepIndex + 1} of {STEPS.length}</p>
				<ol>
					{#each STEPS as s, i (s.id)}
						<li>
							<button
								type="button"
								class={{ current: i === stepIndex, visited: i < stepIndex || i <= wizard.reached }}
								disabled={i > wizard.reached}
								aria-current={i === stepIndex ? 'step' : undefined}
								onclick={() => wizard.go(s.id)}
							>
								<span class="num">{i + 1}</span>{s.title}
							</button>
						</li>
					{/each}
				</ol>
			</nav>
		{/if}

		<main class="card">
			{#if problem}
				<h1>Setup isn't available</h1>
				<p class="muted">{problem}</p>
			{:else if !wizard.answers}
				<p class="muted" role="status">Loading…</p>
			{:else if wizard.view === 'welcome'}
				<Welcome />
			{:else if wizard.view === 'setup'}
				<SetupType />
			{:else if wizard.view === 'account'}
				<Account />
			{:else if wizard.view === 'sections'}
				<Sections />
			{:else if wizard.view === 'folders'}
				<Folders />
			{:else if wizard.view === 'extras'}
				<Extras />
			{:else if wizard.view === 'review'}
				<Review />
			{:else if wizard.view === 'launch'}
				<Launch />
			{:else if wizard.view === 'done'}
				<Done />
			{:else if wizard.view === 'overview'}
				<Overview />
			{:else if wizard.view === 'removed'}
				<Removed />
			{/if}
		</main>
	</div>
</div>

<style>
	.shell {
		min-height: 100dvh;
		background:
			radial-gradient(ellipse at 20% -10%, color-mix(in srgb, var(--action) 14%, transparent), transparent 55%),
			var(--bg);
		padding: 0 clamp(12px, 3vw, 40px) 64px;
	}
	.top {
		display: flex;
		align-items: center;
		gap: var(--s3);
		height: var(--topbar-h);
		max-width: 1120px;
		margin: 0 auto;
	}
	.top img {
		border-radius: 50%;
	}
	.name {
		flex: 1;
		font-family: var(--font-display);
		font-weight: 650;
		font-size: var(--fs-lg);
	}
	.layout {
		max-width: 1120px;
		margin: 0 auto;
		display: grid;
		gap: var(--s5);
	}
	.layout:not(.with-rail) {
		max-width: 920px;
	}
	.with-rail {
		grid-template-columns: 240px 1fr;
		align-items: start;
	}
	.rail {
		position: sticky;
		top: var(--s4);
	}
	.rail ol {
		list-style: none;
		margin: 0;
		padding: 0;
		display: flex;
		flex-direction: column;
		gap: 2px;
	}
	.rail button {
		display: flex;
		align-items: center;
		gap: var(--s3);
		width: 100%;
		min-height: var(--hit);
		padding: 0 var(--s3);
		border-radius: var(--r2);
		text-align: left;
		color: var(--text-lo);
	}
	.rail button.visited {
		color: var(--text-md);
	}
	.rail button:hover:not(:disabled) {
		background: var(--elev1);
	}
	.rail button.current {
		background: var(--elev2);
		color: var(--text-hi);
		font-weight: 600;
	}
	.rail button:disabled {
		cursor: default;
	}
	.num {
		display: inline-grid;
		place-items: center;
		width: 24px;
		height: 24px;
		border-radius: 50%;
		background: var(--elev2);
		font-size: var(--fs-xs);
		font-weight: 600;
	}
	.current .num {
		background: var(--action);
		color: var(--on-action);
	}
	.count {
		display: none;
	}
	.card {
		padding: clamp(20px, 4vw, 40px);
		border-radius: var(--r4);
		background: color-mix(in srgb, var(--elev1) 55%, var(--bg));
		border: 1px solid var(--line-soft);
		box-shadow: var(--shadow-lift);
		min-width: 0;
	}
	@media (max-width: 820px) {
		.with-rail {
			grid-template-columns: 1fr;
		}
		.rail {
			position: static;
		}
		.rail ol {
			display: none;
		}
		.count {
			display: block;
		}
	}
</style>
