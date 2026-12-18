/** Splits a byte stream into parsed JSON lines, carrying a partial line across chunks. */
export function ndjsonSplitter<T>(onItem: (item: T) => void) {
	const decoder = new TextDecoder();
	let buffer = '';
	return {
		push(chunk: Uint8Array) {
			buffer += decoder.decode(chunk, { stream: true });
			const lines = buffer.split('\n');
			buffer = lines.pop() ?? '';
			for (const line of lines) if (line.trim()) onItem(JSON.parse(line) as T);
		},
		end() {
			buffer += decoder.decode();
			if (buffer.trim()) onItem(JSON.parse(buffer) as T);
			buffer = '';
		}
	};
}
