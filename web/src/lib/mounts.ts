import type { InstallState } from './types';

/** Mirrors InstallState::mounts in the server: the second folder of a kind is /media/<kind>-2. */
export function mounts(st: InstallState): [hostPath: string, target: string][] {
	const seen: Record<string, number> = {};
	return st.folders.map((f) => {
		const n = (seen[f.kind] = (seen[f.kind] ?? 0) + 1);
		return [f.host_path, n === 1 ? `/media/${f.kind}` : `/media/${f.kind}-${n}`];
	});
}
