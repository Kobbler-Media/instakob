<script lang="ts">
	import { onMount } from 'svelte';
	import { StatusPill, toasts } from '@koblibs/ui';
	import { get, post } from '../api';
	import { wizard } from '../wizard.svelte';
	import { serviceName, serviceTone } from '../services';
	import { expectedServices } from '../kobload-extras';
	import Apps from './Apps.svelte';
	import Finish from './Finish.svelte';
	import RemoveDialog from '../ui/RemoveDialog.svelte';
	import type { InstallState, Overview } from '../types';

	let overview = $state<Overview | null>(null);
	let error = $state('');
	let removing = $state(false);

	async function refresh() {
		try {
			overview = await get<Overview>('/api/overview');
			error = '';
		} catch (e) {
			error = e instanceof Error ? e.message : String(e);
		}
	}

	onMount(() => {
		void refresh();
		const t = setInterval(refresh, 5000);
		return () => clearInterval(t);
	});

	const unhealthy = $derived(overview?.services.filter((s) => serviceTone(s).tone !== 'ok') ?? []);
	const expected = $derived(overview?.state ? expectedServices(overview.state) : 0);
	const missing = $derived(overview ? overview.services.length < expected : false);
	const stopped = $derived(!!overview && !overview.services_error && overview.services.length === 0);

	async function repair() {
		try {
			await post('/api/launch', { state: overview!.state as InstallState, admin_password: null });
			wizard.view = 'launch';
		} catch (e) {
			toasts.error(e instanceof Error ? e.message : String(e));
		}
	}
</script>

<section class="overview">
	<h1>Your Kobbler</h1>
	{#if error}<p class="err" role="alert">{error}</p>{/if}
	{#if overview?.state}
		<div class={['health', { bad: unhealthy.length || missing }]}>
			<strong>
				{stopped ? 'Kobbler is stopped' : unhealthy.length || missing ? 'Something needs attention' : 'Everything is running'}
			</strong>
			{#if !stopped}<div class="services">
				{#each overview.services as s (s.Service)}
					{const t = $derived(serviceTone(s))}
					<div class="svc"><span>{serviceName(s)}</span><StatusPill label={t.label} tone={t.tone} /></div>
				{/each}
			</div>{/if}
			{#if overview.services_error}<p class="err">{overview.services_error}</p>{/if}
			{#if stopped}
				<p>Your library and settings are still here. Start it with your saved settings.</p>
				<button class="btn btn-primary" type="button" onclick={repair}>Start Kobbler</button>
			{:else if unhealthy.length || missing}
				<p>Starting it again with your saved settings fixes most problems and keeps your library.</p>
				<button class="btn btn-primary" type="button" onclick={repair}>Fix it</button>
			{/if}
		</div>

		<div class="actions">
			{#if !stopped}
				<a class="btn btn-primary" href={overview.urls.kobbler} target="_blank" rel="noreferrer">Open Kobbler</a>
			{/if}
			{#if overview.urls.kobload && !stopped}
				<a class="btn btn-ghost" href={overview.urls.kobload} target="_blank" rel="noreferrer">Open Kobload</a>
			{/if}
			<button class="btn btn-quiet" type="button" onclick={() => wizard.go('welcome')}>Change settings</button>
		</div>

		<h2>Watch and read everywhere</h2>
		<Apps player={overview.urls.player} />
		<Finish />

		<div class="remove">
			<div>
				<strong>Remove Kobbler</strong>
				<p class="muted">Stops it and removes the containers. You choose whether the library goes too.</p>
			</div>
			<button class="btn btn-ghost" type="button" onclick={() => (removing = true)}>Remove…</button>
		</div>
		{#if removing}<RemoveDialog onClose={() => (removing = false)} />{/if}
	{:else if !error}
		<p class="muted" role="status">Loading…</p>
	{/if}
</section>

<style>
	.overview {
		display: flex;
		flex-direction: column;
		gap: var(--s5);
	}
	h1 {
		font-size: var(--fs-2xl);
	}
	h2 {
		font-size: var(--fs-lg);
	}
	.health {
		display: flex;
		flex-direction: column;
		gap: var(--s3);
		padding: var(--s4);
		border-radius: var(--r3);
		background: var(--elev1);
		border: 1px solid var(--line-soft);
	}
	.health.bad {
		border-color: color-mix(in srgb, var(--warn) 55%, transparent);
	}
	.health .btn {
		align-self: flex-start;
	}
	.services {
		display: grid;
		grid-template-columns: repeat(auto-fill, minmax(220px, 1fr));
		gap: var(--s2);
	}
	.svc {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: var(--s2);
		padding: var(--s2) var(--s3);
		border-radius: var(--r2);
		background: var(--elev2);
	}
	.actions {
		display: flex;
		flex-wrap: wrap;
		gap: var(--s3);
	}
	.remove {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		justify-content: space-between;
		gap: var(--s3);
		padding: var(--s4);
		border-radius: var(--r3);
		border: 1px solid color-mix(in srgb, var(--err) 35%, transparent);
	}
	.remove p {
		font-size: var(--fs-sm);
	}
	.err {
		color: var(--err);
	}
</style>
