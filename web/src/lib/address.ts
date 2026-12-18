import type { InstallState } from './types';

type AddressParts = Pick<InstallState, 'address' | 'host_ip'> & { ports: Pick<InstallState['ports'], 'web'> };

export function kobblerUrl(a: AddressParts): string {
	const chosen = a.address.trim().replace(/\/+$/, '');
	return chosen || `http://${a.host_ip || 'localhost'}:${a.ports.web}`;
}

/** Same rule as the server's; null when the address is usable. */
export function addressProblem(address: string): string | null {
	const host = /^https?:\/\/([^/]*)/.exec(address.trim())?.[1];
	if (!host || /\s/.test(address.trim())) {
		return 'Start with http:// or https://, then the name, like https://kobbler.example.com';
	}
	return null;
}
