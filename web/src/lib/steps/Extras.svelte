<script lang="ts">
	import StepFrame from '../ui/StepFrame.svelte';
	import ChoiceCard from '../ui/ChoiceCard.svelte';
	import { wizard } from '../wizard.svelte';
	import type { Ports } from '../types';
	import { addressProblem, kobblerUrl } from '../address';
	import { EXTRAS } from '../kobload-extras';

	const a = $derived(wizard.answers!);
	const host = $derived(wizard.host);
	let showPorts = $state(false);
	let ownAddress = $state(!!wizard.answers?.address);
	const lanUrl = $derived(kobblerUrl({ ...a, address: '' }));
	const problem = $derived(ownAddress ? addressProblem(a.address) : null);

	function useLan() {
		ownAddress = false;
		a.address = '';
	}

	const portFields: { key: keyof Ports; label: string; kobload?: boolean }[] = [
		{ key: 'web', label: 'Kobbler (web)' },
		{ key: 'api', label: 'Kobbler (apps)' },
		{ key: 'kobo_proxy', label: 'Kobo e-readers' },
		{ key: 'kobload_web', label: 'Kobload (web)', kobload: true },
		{ key: 'kobload_api', label: 'Kobload (Kobbler talks to it here)', kobload: true }
	];
</script>

<StepFrame
	title="Extras"
	lead="Optional. Everything works without these, and you can change them by running setup again."
	onNext={() => wizard.next()}
	canNext={!problem}
>
	<h2>How you'll open it</h2>
	<p class="muted">
		The apps, links in notifications and the web player all use this address, so pick the one you'll actually type.
	</p>
	<div class="choices" role="radiogroup" aria-label="Address">
		<ChoiceCard
			selected={!ownAddress}
			title="This computer's network address"
			detail={`${lanUrl}. Works on your home network straight away.`}
			onselect={useLan}
		/>
		<ChoiceCard selected={ownAddress} title="My own web address" detail="A name you've set up that points at this computer." onselect={() => (ownAddress = true)} />
	</div>
	{#if ownAddress}
		<label class="address">
			<span>Web address</span>
			<input class="input" type="url" placeholder="https://kobbler.example.com" bind:value={a.address} aria-invalid={!!problem} />
			{#if problem && a.address}<span class="err">{problem}</span>{/if}
		</label>
		<div class="help">
			<p>
				Setup doesn't create the name or its certificate. Point whatever serves it at
				<code>{lanUrl}</code>. Common ways to get one:
			</p>
			<ul>
				<li>
					<strong>Tailscale</strong>: free, private to your devices, and
					<code>tailscale serve</code> gives you an https address that works away from home.
				</li>
				<li>
					<strong>Your own domain</strong> with Caddy, Nginx Proxy Manager or Traefik. A DNS-challenge
					certificate works even when the name only points at your home network.
				</li>
				<li><strong>Cloudflare Tunnel</strong>: reachable from anywhere without opening ports on your router.</li>
			</ul>
			<p class="muted">
				Everything works on the plain network address too. The browser player is the one part that can be pickier
				without https.
			</p>
		</div>
	{/if}

	<h2>Faster video conversion</h2>
	<p class="muted">
		When a phone or TV can't play a file as it is, Kobbler converts it on the fly. Your graphics chip can do that
		far faster than the processor. Without it, playing as-is is unaffected, but converting 4K for a phone is
		heavy on the processor.
	</p>
	<div class="choices" role="radiogroup" aria-label="Video conversion">
		<ChoiceCard selected={a.hw_accel === 'none'} title="Use the processor" detail="Always works." onselect={() => (a.hw_accel = 'none')} />
		<ChoiceCard
			selected={a.hw_accel === 'dri'}
			title="Intel or AMD graphics"
			detail={host?.dri ? 'Found on this computer.' : "Not found on this computer."}
			disabled={!host?.dri}
			onselect={() => (a.hw_accel = 'dri')}
		/>
		<ChoiceCard
			selected={a.hw_accel === 'nvidia'}
			title="NVIDIA graphics"
			detail={host?.nvidia ? 'Found, with Docker GPU support.' : 'Needs an NVIDIA card and the NVIDIA Container Toolkit.'}
			disabled={!host?.nvidia}
			onselect={() => (a.hw_accel = 'nvidia')}
		/>
	</div>

	{#if a.setup === 'all-in-one'}
		<h2>More places to find things</h2>
		<p class="muted">
			Kobload works with Prowlarr, SABnzbd, Transmission and debrid services you already have. These run here
			instead, or as well.
		</p>
		<div class="choices" role="group" aria-label="More for Kobload">
			{#each EXTRAS as e (e.id)}
				<ChoiceCard
					multiple
					selected={a.kobload_extras[e.id]}
					title={e.label}
					detail={e.detail}
					onselect={() => (a.kobload_extras[e.id] = !a.kobload_extras[e.id])}
				/>
			{/each}
		</div>
	{/if}

	<button class="btn btn-ghost btn-sm toggle" type="button" aria-expanded={showPorts} onclick={() => (showPorts = !showPorts)}>
		{showPorts ? 'Hide' : 'Show'} network ports
	</button>
	{#if showPorts}
		<div class="ports">
			{#each portFields as f (f.key)}
				{#if !f.kobload || a.setup === 'all-in-one'}
					<label>
						<span>{f.label}</span>
						<input class="input" type="number" min="1" max="65535" bind:value={a.ports[f.key]} disabled={wizard.installed} />
					</label>
				{/if}
			{/each}
		</div>
		{#if wizard.installed}<p class="muted">Ports can't be changed on an existing install yet.</p>{/if}
	{/if}
</StepFrame>

<style>
	h2 {
		font-size: var(--fs-lg);
	}
	.address {
		max-width: 480px;
	}
	.err {
		color: var(--err);
	}
	.help {
		display: flex;
		flex-direction: column;
		gap: var(--s2);
		padding: var(--s4);
		border-radius: var(--r3);
		background: var(--elev1);
		border: 1px solid var(--line-soft);
		font-size: var(--fs-sm);
	}
	.help ul {
		margin: 0;
		padding-left: 18px;
		display: flex;
		flex-direction: column;
		gap: var(--s2);
	}
	code {
		overflow-wrap: anywhere;
	}
	.choices {
		display: flex;
		flex-direction: column;
		gap: var(--s3);
	}
	.toggle {
		align-self: flex-start;
	}
	.ports {
		display: grid;
		grid-template-columns: repeat(auto-fill, minmax(200px, 1fr));
		gap: var(--s3);
	}
	label {
		display: flex;
		flex-direction: column;
		gap: 6px;
		font-size: var(--fs-sm);
		color: var(--text-md);
	}
</style>
