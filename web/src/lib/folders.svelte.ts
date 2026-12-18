import { post } from './api';
import type { FolderCheck } from './types';

/** Folder check results by path, shared by every row so the same path is checked once. */
class FolderChecks {
	results = $state<Record<string, FolderCheck | 'checking'>>({});

	async check(path: string) {
		const p = path.trim();
		if (!p || this.results[p]) return;
		this.results[p] = 'checking';
		try {
			this.results[p] = (await post<FolderCheck>('/api/folders/check', { path: p }))!;
		} catch (e) {
			this.results[p] = { ok: false, entries: 0, sample: [], writable: false, error: e instanceof Error ? e.message : String(e) };
		}
	}

	recheck(path: string) {
		delete this.results[path.trim()];
		return this.check(path);
	}

	ok(path: string): boolean {
		const r = this.results[path.trim()];
		return typeof r === 'object' && r.ok;
	}
}

export const folderChecks = new FolderChecks();
