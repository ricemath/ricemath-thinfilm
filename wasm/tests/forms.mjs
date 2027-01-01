// Number forms of the JavaScript package: F32 and Ratio, checked against the plain functions.
// Run: node --test wasm/tests/forms.mjs [module.wasm] (after the WebAssembly build step of tools/gate.sh)
import assert from 'node:assert/strict';
import {readFileSync as read} from 'node:fs';
import {test} from 'node:test';
import * as wrapper from '../js/thinfilm.js';

const wasm = process.env.THINFILM_WASM ?? 'target/wasm/thinfilm.wasm';
const m = await wrapper.load(read(wasm));
const list = read(new URL('../../docs/number-forms.tsv', import.meta.url), 'utf8').trim().split('\n').slice(1)
  .map(line => Object.fromEntries(line.split('\t').map((v, i) => [i, v]).map(([i, v]) => [['module', 'function', 'f64', 'f32', 'uncertain', 'ratio', 'integer', 'formula', 'example'][i], v])));
const camel = name => name.replace(/_(\w)/g, (_, c) => c.toUpperCase());
const forms = await import('../js/forms.js');

test('each form of the list is there or has a reason', () => {
  const reasons = read(new URL('../js/README.md', import.meta.url), 'utf8');
  for (const row of list) {
    if (row.f32 === '-' && row.ratio === '-') continue;
    const member = Object.keys(m.f64).find(k => k.toLowerCase() === camel(row.function).toLowerCase());
    if (!member) continue; // a function that the module does not have
    if (row.f32 !== '-') assert.equal(typeof m.f64[`${member}F32`], 'function', `${member}F32`);
    if (row.ratio !== '-') {
      const has = typeof m.f64[`${member}Ratio`] === 'function';
      assert.ok(has || reasons.includes(`\`${member}\``), `${member}Ratio: no form and no reason`);
    }
    assert.ok(forms.FORMS[member], `${member}: no generated entry`);
  }
});

test('F32 equals the plain f32 call and gives a single-precision number', () => {
  const plain = m.f32.brewsterAngle(1, 1.5);
  const single = m.f64.brewsterAngleF32(1, 1.5);
  assert.equal(single, plain);
  assert.equal(single, Math.fround(single));
  assert.equal(m.f64.brewsterAngleF32(0.1, 0.3), m.f32.brewsterAngle(Math.fround(0.1), Math.fround(0.3)));
});

test('F32 with a value above the range of f32 is an error', () => {
  assert.throws(() => m.f64.brewsterAngleF32(1e39, 1.5), wrapper.ThinfilmError);
});

test('Ratio with whole numbers and ratios gives the plain result', () => {
  assert.equal(m.f64.brewsterAngleRatio(1n, 3n), m.f64.brewsterAngle(1, 3));
  assert.equal(m.f64.brewsterAngleRatio({num: 3n, den: 2n}, 1n), m.f64.brewsterAngle(1.5, 1));
  assert.equal(m.f64.brewsterAngleRatio({num: 3n, den: 2n}, {num: 1n, den: 4n}), m.f64.brewsterAngle(1.5, 0.25));
});

test('Ratio gives an exact result as { num, den }', () => {
  // 0.25 + 0.5*0.25*0.25*0.5^2 / (1 - 0.5*0.5*0.5^2) for cascadeReflectance with these inputs
  const r = m.f64.cascadeReflectanceRatio({num: 1n, den: 4n}, {num: 1n, den: 2n}, {num: 1n, den: 4n}, {num: 1n, den: 2n}, {num: 1n, den: 4n}, {num: 1n, den: 2n});
  assert.equal(typeof r.num, 'bigint');
  assert.ok(r.den > 0n);
  const plain = m.f64.cascadeReflectance(0.25, 0.5, 0.25, 0.5, 0.25, 0.5);
  assert.ok(Math.abs(Number(r.num) / Number(r.den) - plain) < 1e-15);
});

test('Ratio refuses 2^53 + 1, a denominator of 0 and a value outside 64 bits', () => {
  assert.throws(() => m.f64.brewsterAngleRatio(2n ** 53n + 1n, 1n), wrapper.ThinfilmError);
  assert.throws(() => m.f64.brewsterAngleRatio({num: 1n, den: 0n}, 1n), wrapper.ThinfilmError);
  assert.throws(() => m.f64.brewsterAngleRatio(2n ** 63n, 1n), wrapper.ThinfilmError);
  assert.throws(() => m.f64.brewsterAngleRatio(1.5, 1n), wrapper.ThinfilmError);
  assert.throws(() => m.f64.cascadeReflectanceRatio(1n, 1n, 1n, 1n, 1n, 1n), wrapper.ThinfilmError);
});
