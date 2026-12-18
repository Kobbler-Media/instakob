export function gb(bytes: number | null | undefined): string {
	if (bytes == null) return 'unknown';
	return `${(bytes / 1024 ** 3).toFixed(bytes < 10 * 1024 ** 3 ? 1 : 0)} GB`;
}
