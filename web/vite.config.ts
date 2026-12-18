import { sveltekit } from '@sveltejs/kit/vite';
import adapter from '@sveltejs/adapter-static';
import { vitePreprocess } from '@sveltejs/vite-plugin-svelte';
import { searchForWorkspaceRoot } from 'vite';
import { defineConfig } from 'vitest/config';

export default defineConfig({
	plugins: [
		sveltekit({
			preprocess: vitePreprocess(),
			adapter: adapter({ fallback: 'index.html' })
		})
	],
	server: {
		port: 5199,
		fs: { allow: [searchForWorkspaceRoot(process.cwd())] },
		proxy: { '/api': { target: process.env.INSTAKOB_API ?? 'http://localhost:8099' } }
	},
	test: { include: ['src/**/*.test.ts'], environment: 'node' }
});
