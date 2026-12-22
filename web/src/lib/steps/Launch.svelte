<script lang="ts">
	import { onMount } from 'svelte';
	import { StatusPill, copyText, toasts } from '@koblibs/ui';
	import { stream } from '../api';
	import { wizard } from '../wizard.svelte';
	import { serviceName, serviceTone } from '../services';
	import type { LaunchEvent, Phase, ServiceStatus } from '../types';

	const PHASES: { id: Phase; label: string }[] = [
		{ id: 'prepare', label: 'Saving your settings' },
		{ id: 'pull', label: 'Downloading Kobbler' },
		{ id: 'start', label: 'Starting everything' },
		{ id: 'wait', label: 'Waiting for it to be ready' }
	];

	let phase = $state<Phase | null>(null);
	let lines = $state<string[]>([]);
	let services = $state<ServiceStatus[]>([]);
	let failed = $state<{ message: string; logs: string } | null>(null);
	let lost = $state(false);
	let showLog = $state(false);

	function apply(e: LaunchEvent) {
		switch (e.type) {
			case 'phase':
				phase = e.phase;
				break;
			case 'line':
				lines.push(e.text);
				if (lines.length > 400) lines.splice(0, lines.length - 400);
				break;
			case 'services':
				services = e.services;
				break;
			case 'failed':
				failed = { message: e.message, logs: e.logs };
				break;
			case 'done':
				wizard.view = 'done';
				break;
		}
	}

	async function follow() {
		phase = null;
		lines = [];
		services = [];
		failed = null;
		lost = false;
		try {
			await stream<LaunchEvent>('/api/launch/events', apply);
		} catch {
			lost = true;
		}
	}

	async function retry() {
		try {
			await wizard.launch();
			await follow();
		} catch (e) {
			toasts.error(e instanceof Error ? e.message : String(e));
		}
	}

	onMount(() => void follow());

	const current = $derived(phase ? PHASES.findIndex((p) => p.id === phase) : -1);
	const diagnostics = $derived(
		failed ? `${failed.message}\n\n${failed.logs}\n\n--- setup log ---\n${lines.join('\n')}` : ''
	);
</script>

<section class="launch" aria-live="polite">
	<h1>{failed ? 'Setup hit a problem' : wizard.installed ? 'Applying your changes' : 'Setting up Kobbler'}</h1>

	<ol class="phases">
		{#each PHASES as p, i (p.id)}
			{const state = $derived(failed && i === current ? 'bad' : i < current ? 'done' : i === current ? 'now' : 'todo')}
			<li class={state}>
				<span class="mark" aria-hidden="true"></span>
				<span>{p.label}</span>
				{#if i === current && !failed && p.id === 'pull' && lines.length}
					<small class="muted tail">{lines[lines.length - 1]}</small>
				{/if}
			</li>
		{/each}
	</ol>

	{#if services.length}
		<div class="services">
			{#each services as s (s.Service)}
				{const t = $derived(serviceTone(s))}
				<div class="svc"><span>{serviceName(s)}</span><StatusPill label={t.label} tone={t.tone} /></div>
			{/each}
		</div>
		{#if phase === 'wait' && !failed}
			<p class="muted">The first start sets up Kobbler's database, which can take a minute or two.</p>
		{/if}
	{/if}

	{#if failed}
		<div class="failure" role="alert">
			<p><strong>{failed.message}</strong></p>
			{#if failed.logs}<pre>{failed.logs}</pre>{/if}
			<div class="actions">
				<button class="btn btn-primary" type="button" onclick={retry}>Try again</button>
				<button class="btn btn-quiet" type="button" onclick={() => wizard.go('review')}>Change settings</button>
				<button class="btn btn-ghost" type="button" onclick={() => copyText(diagnostics, 'Diagnostics copied')}>Copy diagnostics</button>
			</div>
		</div>
	{/if}

	{#if lost}
		<p class="err" role="alert">Lost touch with setup. <button class="btn btn-ghost btn-sm" type="button" onclick={follow}>Reconnect</button></p>
	{/if}

	<button class="btn btn-ghost btn-sm toggle" type="button" aria-expanded={showLog} onclick={() => (showLog = !showLog)}>
		{showLog ? 'Hide' : 'Show'} details
	</button>
	{#if showLog}<pre class="log">{lines.join('\n')}</pre>{/if}
</section>

<style>
	.launch {
		display: flex;
		flex-direction: column;
		gap: var(--s5);
	}
	h1 {
		font-size: var(--fs-2xl);
	}
	.phases {
		list-style: none;
		margin: 0;
		padding: 0;
		display: flex;
		flex-direction: column;
		gap: var(--s3);
	}
	.phases li {
		display: grid;
		grid-template-columns: 24px 1fr;
		align-items: center;
		gap: 2px var(--s3);
		font-size: var(--fs-lg);
	}
	.todo {
		color: var(--text-lo);
	}
	.mark {
		width: 20px;
		height: 20px;
		border-radius: 50%;
		border: 2px solid var(--line);
	}
	.done .mark {
		border-color: var(--ok);
		background: radial-gradient(circle, var(--ok) 0 5px, transparent 6px);
	}
	.now .mark {
		border-color: var(--line);
		border-top-color: var(--action);
		animation: spin 0.8s linear infinite;
	}
	.bad .mark {
		border-color: var(--err);
		background: var(--err);
	}
	@keyframes spin {
		to {
			transform: rotate(360deg);
		}
	}
	.tail {
		grid-column: 2;
		font-size: var(--fs-xs);
		white-space: nowrap;
		overflow: hidden;
		text-overflow: ellipsis;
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
		background: var(--elev1);
		border: 1px solid var(--line-soft);
	}
	.failure {
		display: flex;
		flex-direction: column;
		gap: var(--s3);
		padding: var(--s4);
		border-radius: var(--r3);
		border: 1px solid color-mix(in srgb, var(--err) 50%, transparent);
		background: color-mix(in srgb, var(--err) 8%, var(--elev1));
	}
	.actions {
		display: flex;
		flex-wrap: wrap;
		gap: var(--s2);
	}
	pre {
		margin: 0;
		max-height: 320px;
		overflow: auto;
		padding: var(--s3);
		border-radius: var(--r2);
		background: var(--bg);
		font-size: var(--fs-xs);
		white-space: pre-wrap;
	}
	.toggle {
		align-self: flex-start;
	}
	.err {
		color: var(--err);
	}
</style>
