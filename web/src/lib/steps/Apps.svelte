<script lang="ts">
	let { player }: { player: string } = $props();

	const RELEASES = 'https://github.com/Kobbler-Media/kobapp/releases/latest';
</script>

<div class="apps">
	<article>
		<h3>In a web browser</h3>
		<p>Any computer, phone or tablet on your network can play from <a href={player} target="_blank" rel="noreferrer">{player}</a>.</p>
	</article>
	<article>
		<h3>Android phones and TVs</h3>
		<p>
			Install the Kobbler app from <a href={RELEASES} target="_blank" rel="noreferrer">its download page</a>, then pair it with
			the PIN from your profile in Kobbler. It keeps itself up to date.
		</p>
	</article>
	<article>
		<h3>Linux desktop</h3>
		<p>The same app runs on Linux: it's on the <a href={RELEASES} target="_blank" rel="noreferrer">download page</a> too.</p>
	</article>
	<article>
		<h3>Kobo e-readers</h3>
		<p>Kobbler syncs books straight to a Kobo. Each person finds their own sync address under their profile in Kobbler.</p>
	</article>
	<article class="love">
		<h3>iPhone and iPad <span class="tag">Needs love</span></h3>
		<p>
			The app runs on iOS, but there's no App Store or TestFlight build yet. Until there is, the web player works in
			Safari.
		</p>
	</article>
</div>

<style>
	.apps {
		display: grid;
		grid-template-columns: repeat(auto-fill, minmax(240px, 1fr));
		gap: var(--s3);
	}
	article {
		display: flex;
		flex-direction: column;
		gap: var(--s2);
		padding: var(--s4);
		border-radius: var(--r3);
		background: var(--elev1);
		border: 1px solid var(--line-soft);
	}
	h3 {
		font-size: var(--fs-md);
		display: flex;
		align-items: center;
		gap: var(--s2);
	}
	p {
		color: var(--text-md);
		font-size: var(--fs-sm);
	}
	a {
		color: var(--action);
		text-decoration: underline;
		overflow-wrap: anywhere;
	}
	.tag {
		padding: 2px 8px;
		border-radius: var(--pill);
		font-size: var(--fs-xs);
		background: color-mix(in srgb, var(--acc-wanted) 20%, transparent);
		color: var(--acc-wanted);
	}
</style>
