import { describe, expect, it } from 'vitest';
import { ndjsonSplitter } from './ndjson';

describe('ndjsonSplitter', () => {
	it('joins lines split across chunks', () => {
		const got: unknown[] = [];
		const s = ndjsonSplitter((x) => got.push(x));
		const enc = new TextEncoder();
		s.push(enc.encode('{"a":1}\n{"b"'));
		s.push(enc.encode(':2}\n\n{"c":3}'));
		s.end();
		expect(got).toEqual([{ a: 1 }, { b: 2 }, { c: 3 }]);
	});
});
