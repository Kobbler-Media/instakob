<script lang="ts">
	import { onMount } from 'svelte';
	import StepFrame from '../ui/StepFrame.svelte';
	import Fact from '../ui/Fact.svelte';
	import { wizard } from '../wizard.svelte';
	import { gb } from '../format';

	let error = $state('');

	async function probe() {
		error = '';
		try {
			await wizard.probeHost();
		} catch (e) {
			error = e instanceof Error ? e.message : String(e);
		}
	}

	onMount(() => {
		if (!wizard.host) void probe();
	});

	const host = $derived(wizard.host);
	const portClashes = $derived(
		host ? [5173, 6766, 6767, 5174, 7080, 4222].filter((p) => host.ports_in_use.includes(p)) : []
	);
</script>

<StepFrame
	title="Let's get Kobbler running"
	lead="This sets up Kobbler, your own streaming and reading server, on this computer. It takes a few minutes, and you can run it again any time to change things or fix problems."
	canNext={!!host && host.blockers.length === 0}
	onNext={() => wizard.next()}
	showBack={false}
>
	{#if error}
		<p class="err" role="alert">{error}</p>
		<button class="btn btn-quiet" type="button" onclick={probe}>Check again</button>
	{:else if !host}
		<p class="checking" role="status"><span class="spin" aria-hidden="true"></span>Checking this computer…</p>
	{:else}
		<div class="facts">
			<Fact label="Docker" value={host.docker_version || 'not found'} tone={host.docker_version ? 'ok' : 'bad'} />
			<Fact label="Docker Compose" value={host.compose_version || 'not found'} tone={host.compose_version ? 'ok' : 'bad'} />
			<Fact label="Processor" value="{host.cpus} cores" tone={host.cpus >= 2 ? 'ok' : 'want'} note={host.cpus >= 2 ? 'Good' : 'Slow'} />
			<Fact label="Memory" value={gb(host.memory_bytes)} tone={host.memory_bytes >= 2 * 1024 ** 3 ? 'ok' : 'bad'} />
			<Fact label="Free space" value={gb(host.disk_free_bytes)} tone={host.disk_free_bytes == null || host.disk_free_bytes >= 10 * 1024 ** 3 ? 'ok' : 'bad'} />
			<Fact label="Network address" value={host.host_ip || 'unknown'} tone={host.host_ip ? 'ok' : 'want'} />
			<Fact
				label="Graphics"
				value={host.nvidia ? 'NVIDIA' : host.dri ? 'Intel / AMD' : 'None found'}
				tone={host.nvidia || host.dri ? 'ok' : 'quiet'}
				note={host.nvidia || host.dri ? 'Can speed up video' : 'Optional'}
			/>
		</div>
		{#each host.blockers as b (b)}<p class="err" role="alert">{b}</p>{/each}
		{#each host.warnings as w (w)}<p class="warn">{w}</p>{/each}
		{#if portClashes.length}
			<p class="muted">
				Something on this computer already uses port {portClashes.join(', ')}. Kobbler will use the next free ones instead.
			</p>
		{/if}
	{/if}
</StepFrame>

<style>
	.facts {
		border-radius: var(--r3);
		background: var(--elev1);
		border: 1px solid var(--line-soft);
	}
	.checking {
		display: flex;
		align-items: center;
		gap: var(--s3);
		color: var(--text-md);
	}
	.spin {
		width: 18px;
		height: 18px;
		border-radius: 50%;
		border: 2px solid var(--line);
		border-top-color: var(--action);
		animation: spin 0.8s linear infinite;
	}
	@keyframes spin {
		to {
			transform: rotate(360deg);
		}
	}
	.err {
		color: var(--err);
	}
	.warn {
		color: var(--warn);
	}
</style>
