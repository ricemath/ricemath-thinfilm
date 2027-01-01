// Check handwritten declarations against source exports and the loaded wrapper.
import assert from 'node:assert/strict';
import {readFileSync as read} from 'node:fs';
import * as wrapper from '../js/thinfilm.js';

const source = read(new URL('../js/thinfilm.js', import.meta.url), 'utf8');
const types = read(new URL('../js/thinfilm.d.ts', import.meta.url), 'utf8');
const names = (text, pattern) => [...text.matchAll(pattern)].map(m => m[1]).sort();
assert.doesNotMatch(source, /\bexport\s*(?:\{|default\b)/);
const values = /\bexport\s+(?:async\s+)?(?:const|let|var|function|class)\s+(\w+)/g;
assert.deepEqual(names(source, values), Object.keys(wrapper).sort());
assert.deepEqual(names(types, values), Object.keys(wrapper).sort());
const body = types.match(/export interface Functions(?: extends \w+)?\s*\{([^}]+)\}/)?.[1];
assert.ok(body, 'missing Functions declaration');
const m = await wrapper.load(read(process.argv[2] ?? 'target/wasm/thinfilm.wasm'));
const forms = read(new URL('../js/forms.d.ts', import.meta.url), 'utf8').match(/export interface FormFunctions\s*\{([^}]+)\}/)?.[1] ?? '';
const members = [...new Set(names(body, /^\s*(\w+)\s*\(/gm).concat(names(forms, /^\s*(\w+)\s*\(/gm)))].sort(); // overloads repeat a name
assert.deepEqual(members, Object.keys(m.f64).sort());
assert.deepEqual(members, Object.keys(m.f32).sort());
const pkg = JSON.parse(read(new URL('../js/package.json', import.meta.url), 'utf8'));
assert.ok(!('private' in pkg), 'the npm package is public');
for (const key of ['dependencies', 'devDependencies', 'peerDependencies', 'optionalDependencies']) {
  assert.equal(Object.keys(pkg[key] ?? {}).length, 0, key);
}
console.log(`types check: ${Object.keys(wrapper).length} exports, ${members.length} Functions members`);
