<script lang="ts">
	import { onMount } from 'svelte';
	import { get } from '../api';
	import { wizard } from '../wizard.svelte';
	import Apps from './Apps.svelte';
	import Finish from './Finish.svelte';
	import { mounts } from '../mounts';
	import { pickedExtras } from '../kobload-extras';
	import type { Overview } from '../types';

	let overview = $state<Overview | null>(null);

	onMount(async () => {
		[overview] = await Promise.all([get<Overview>('/api/overview'), wizard.load(true)]);
	});

	const st = $derived(overview?.state);
	const inKobload = $derived(st ? pickedExtras(st).filter((e) => e.after) : []);
</script>

<section class="done">
	<h1>Kobbler is ready</h1>
	{#if overview && st}
		<p class="lead">Sign in as <strong>{st.admin.email}</strong> with the password you chose.</p>
		<div class="open">
			<a class="btn btn-primary big" href={overview.urls.kobbler} target="_blank" rel="noreferrer">Open Kobbler</a>
			{#if overview.urls.kobload}
				<a class="btn btn-ghost" href={overview.urls.kobload} target="_blank" rel="noreferrer">Open Kobload</a>
			{/if}
		</div>

		<div class="next">
			<h2>Two things to do in Kobbler</h2>
			<ol>
				<li>Add a free TMDB key under Settings so films and shows get posters, details and Discover rows.</li>
				<li>
					Add your folders as libraries. Inside Kobbler they're at:
					<ul>
						{#each mounts(st) as [hostPath, target] (target)}
							<li><code>{hostPath}</code> → <code>{target}</code></li>
						{/each}
					</ul>
				</li>
			</ol>
			<p class="muted">A later version of this setup does both for you.</p>
		</div>

		{#if inKobload.length}
			<div class="next">
				<h2>And in Kobload</h2>
				<ul>
					{#each inKobload as e (e.id)}<li><strong>{e.label}</strong>: {e.after}</li>{/each}
				</ul>
			</div>
		{/if}

		<h2>Watch and read everywhere</h2>
		<Apps player={overview.urls.player} />
		<Finish />
	{:else}
		<p class="muted" role="status">Loading…</p>
	{/if}
</section>

<style>
	.done {
		display: flex;
		flex-direction: column;
		gap: var(--s5);
	}
	h1 {
		font-size: var(--fs-3xl);
	}
	h2 {
		font-size: var(--fs-lg);
	}
	.lead {
		color: var(--text-md);
	}
	.open {
		display: flex;
		flex-wrap: wrap;
		gap: var(--s3);
	}
	.big {
		min-height: 52px;
		padding: 0 32px;
		font-size: var(--fs-lg);
	}
	.next {
		display: flex;
		flex-direction: column;
		gap: var(--s3);
		padding: var(--s4);
		border-radius: var(--r3);
		background: var(--elev1);
		border: 1px solid var(--line-soft);
	}
	ol {
		margin: 0;
		padding-left: 20px;
		display: flex;
		flex-direction: column;
		gap: var(--s2);
	}
	ul {
		margin: var(--s2) 0 0;
		padding-left: 18px;
		font-size: var(--fs-sm);
	}
	code {
		overflow-wrap: anywhere;
	}
</style>
