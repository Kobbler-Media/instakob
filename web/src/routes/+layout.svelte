<script lang="ts">
	import '@fontsource-variable/inter';
	import '@fontsource-variable/inter-tight';
	import '@koblibs/ui/styles/base.css';
	import { Toaster } from '@koblibs/ui';

	let { children } = $props();
</script>

{@render children()}
<Toaster />
