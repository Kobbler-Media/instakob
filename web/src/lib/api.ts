import { replaceState } from '$app/navigation';
import { ndjsonSplitter } from './ndjson';

const TOKEN_KEY = 'instakob-token';

/** The wizard link carries its token in the fragment, which never reaches a server or a log. */
export function takeToken(): string | null {
	const match = location.hash.match(/token=([0-9a-f]+)/i);
	if (match) {
		sessionStorage.setItem(TOKEN_KEY, match[1]);
		replaceState(location.pathname, {});
	}
	return sessionStorage.getItem(TOKEN_KEY);
}

export class ApiError extends Error {
	constructor(
		public status: number,
		message: string
	) {
		super(message);
	}
}

function headers(json: boolean): HeadersInit {
	const h: Record<string, string> = { Authorization: `Bearer ${sessionStorage.getItem(TOKEN_KEY) ?? ''}` };
	if (json) h['Content-Type'] = 'application/json';
	return h;
}

async function send(path: string, init: RequestInit): Promise<Response> {
	let res: Response;
	try {
		res = await fetch(path, init);
	} catch {
		throw new ApiError(0, 'Setup has stopped. Run the install command again to carry on.');
	}
	if (!res.ok) {
		const body = await res.json().catch(() => null);
		throw new ApiError(res.status, body?.error ?? `Request failed (${res.status})`);
	}
	return res;
}

export async function get<T>(path: string): Promise<T> {
	return (await send(path, { headers: headers(false) })).json();
}

export async function post<T>(path: string, body?: unknown): Promise<T | null> {
	const res = await send(path, {
		method: 'POST',
		headers: headers(body !== undefined),
		body: body === undefined ? undefined : JSON.stringify(body)
	});
	const text = await res.text();
	return text ? (JSON.parse(text) as T) : null;
}

export async function stream<T>(path: string, onItem: (item: T) => void, signal?: AbortSignal): Promise<void> {
	const res = await send(path, { headers: headers(false), signal });
	const reader = res.body?.getReader();
	if (!reader) return;
	const split = ndjsonSplitter(onItem);
	for (;;) {
		const { done, value } = await reader.read();
		if (done) break;
		split.push(value);
	}
	split.end();
}
