import { describe, expect, it } from 'vitest';
import { addressProblem, kobblerUrl } from './address';

const base = { address: '', host_ip: '192.168.1.20', ports: { web: 5173 } };

describe('kobblerUrl', () => {
	it('uses the LAN address until one is chosen', () => {
		expect(kobblerUrl(base)).toBe('http://192.168.1.20:5173');
		expect(kobblerUrl({ ...base, host_ip: '' })).toBe('http://localhost:5173');
		expect(kobblerUrl({ ...base, address: ' https://kobbler.home.example/ ' })).toBe('https://kobbler.home.example');
	});
});

describe('addressProblem', () => {
	it.each([
		['https://kobbler.home.example', null],
		['http://192.168.1.5:8080', null],
		['kobbler.home', 'scheme'],
		['https://', 'scheme'],
		['https://my kobbler', 'scheme']
	])('%s', (address, problem) => {
		expect(addressProblem(address) === null ? null : 'scheme').toBe(problem);
	});
});
