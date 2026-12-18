<script lang="ts">
	import StepFrame from '../ui/StepFrame.svelte';
	import { copyText } from '@koblibs/ui';
	import { wizard } from '../wizard.svelte';

	const a = $derived(wizard.answers!);
	let confirm = $state(wizard.password);
	let generated = $state('');

	function generate() {
		const alphabet = 'abcdefghjkmnpqrstuvwxyzABCDEFGHJKMNPQRSTUVWXYZ23456789';
		const bytes = crypto.getRandomValues(new Uint8Array(16));
		generated = Array.from(bytes, (b) => alphabet[b % alphabet.length]).join('');
		wizard.password = generated;
		confirm = generated;
	}

	const tooShort = $derived(wizard.password.length > 0 && wizard.password.length < 8);
	const mismatch = $derived(confirm.length > 0 && confirm !== wizard.password);
	const ok = $derived(
		a.admin.email.trim().length > 0 && (wizard.installed || (wizard.password.length >= 8 && confirm === wizard.password))
	);
</script>

<StepFrame
	title="Your account"
	lead="You'll sign in to Kobbler and Kobload with this. You can add the rest of your household once it's running."
	canNext={ok}
	onNext={() => wizard.next()}
>
	<label class="field">
		<span>Your name</span>
		<input class="input" autocomplete="name" bind:value={a.admin.name} placeholder="Optional" />
	</label>
	<label class="field">
		<span>Email or user name</span>
		<input class="input" autocomplete="username" bind:value={a.admin.email} disabled={wizard.installed} />
		<small>Only used to sign in. Nothing is sent to it.</small>
	</label>
	{#if wizard.installed}
		<p class="muted">Your account already exists, so its password stays as it is.</p>
	{:else}
		<label class="field">
			<span>Password</span>
			<input
				class="input"
				type="password"
				autocomplete="new-password"
				bind:value={wizard.password}
				oninput={() => (generated = '')}
			/>
			{#if tooShort}<small class="err">At least 8 characters.</small>{/if}
		</label>
		<label class="field">
			<span>Password again</span>
			<input class="input" type="password" autocomplete="new-password" bind:value={confirm} />
			{#if mismatch}<small class="err">The two passwords don't match.</small>{/if}
		</label>
		<div class="gen">
			<button class="btn btn-quiet btn-sm" type="button" onclick={generate}>Make one up for me</button>
			{#if generated}
				<code>{generated}</code>
				<button class="btn btn-ghost btn-sm" type="button" onclick={() => copyText(generated, 'Password copied')}>Copy</button>
				<span class="muted">Save it somewhere now: it won't be shown again.</span>
			{/if}
		</div>
	{/if}
</StepFrame>

<style>
	.field {
		display: flex;
		flex-direction: column;
		gap: 6px;
		max-width: 420px;
		font-size: var(--fs-sm);
		color: var(--text-md);
	}
	small {
		color: var(--text-lo);
	}
	.err {
		color: var(--err);
	}
	.gen {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: var(--s3);
	}
	code {
		padding: 6px 10px;
		border-radius: var(--r1);
		background: var(--elev2);
		font-size: var(--fs-md);
	}
	.gen .muted {
		font-size: var(--fs-sm);
	}
</style>
