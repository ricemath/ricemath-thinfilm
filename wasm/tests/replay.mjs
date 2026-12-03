// Replay the native producer's complete fixture stream through the public wrapper.
import assert from 'node:assert/strict';
import {readFileSync as read} from 'node:fs';
import {load, ThinfilmError} from '../js/thinfilm.js';

const module = await WebAssembly.compile(read(process.argv[2] ?? 'target/wasm/thinfilm.wasm'));
assert.deepEqual(WebAssembly.Module.imports(module), [], 'module must have no imports');
const m = await load(module);
const view = new DataView(new ArrayBuffer(8));
const bits = value => {
  view.setFloat64(0, value, true);
  return view.getBigUint64(0, true).toString(16).padStart(16, '0');
};
const decode = text => text === '-' ? [] : text.split(';').map(hex => {
  assert.match(hex, /^[0-9a-f]{16}$/);
  view.setBigUint64(0, BigInt(`0x${hex}`), true);
  return view.getFloat64(0, true);
});
const encode = values => values.length ? values.map(bits).join(';') : '-';
let count = 0, differences = 0, end;
const seen = {f64: new Set(), f32: new Set()};
const different = message => {
  if (++differences <= 20) console.error(message);
};
const lines = read(process.argv[3] ?? 'target/wasm/fixture_results.tsv', 'utf8').trimEnd().split('\n');
for (const line of lines) {
  if (line.startsWith('END ')) {
    assert.equal(end, undefined, 'duplicate END');
    assert.match(line, /^END \d+$/);
    end = Number(line.slice(4));
    continue;
  }
  assert.equal(end, undefined, 'row after END');
  const columns = line.split('\t');
  assert.equal(columns.length, 8, 'malformed R row');
  const [tag, type, number, label, args, expected, status, field] = columns;
  assert.equal(tag, 'R');
  assert.ok(Object.hasOwn(seen, type), 'unknown precision');
  const index = Number(number);
  assert.ok(Number.isInteger(index) && index >= 0 && index < m.functionNames.length);
  seen[type].add(index);
  const values = decode(args);
  decode(expected);
  let actual = [], code = 0, input = '-';
  try { actual = m[type].call(m.functionNames[index], values); }
  catch (error) {
    if (!(error instanceof ThinfilmError)) throw error;
    code = error.status;
    input = error.input || '-';
  }
  if (String(code) !== status || encode(actual) !== expected || input !== field) {
    different(`${type} ${number} ${label}: expected ${status}/${expected}/${field}, got ${code}/${encode(actual)}/${input}`);
  }
  count++;
}
if (end !== count) different(`END count: expected ${end}, got ${count}`);
for (const type of Object.keys(seen)) {
  for (let i = 0; i < m.functionNames.length; i++) {
    if (!seen[type].has(i)) different(`${type}: no fixture line for function ${i}`);
  }
}
// Three result shapes, in both precisions, exercise named argument encoding too.
for (const f of [m.f64, m.f32]) {
  assert.equal(bits(f.brewsterAngle(1, 1.5)), bits(f.call('brewster_angle', [1, 1.5])[0]));
  const z = f.normalIndex({re: 1.5, im: 0}, 0.2);
  assert.equal(encode([z.re, z.im]), encode(f.call('normal_index', [1.5, 0, 0.2])));
  assert.equal(encode(f.chromaticity([1, 2, 3])), encode(f.call('chromaticity', [1, 2, 3])));
}
if (differences) process.exitCode = 1;
else console.log(`wasm replay: ${count} fixture rows with equal bits`);
