// Proof of tests/features/uncertain_javascript.feature: records { value, stdDev } through the wrapper.
// Run: node --test wasm/tests/uncertain.mjs [module.wasm]; default module target/wasm/thinfilm.wasm.
import assert from 'node:assert/strict';
import {readFileSync as read} from 'node:fs';
import {test, mock} from 'node:test';
import {load, ThinfilmError} from '../js/thinfilm.js';

const m = await load(read(process.env.THINFILM_WASM ?? 'target/wasm/thinfilm.wasm'));
const source = read(new URL('../js/thinfilm.js', import.meta.url), 'utf8');
const rec = (value, stdDev) => ({value, stdDev});
const cx = (re, im, s) => ({re: rec(re, s), im: rec(im, s)});
const bitsOf = x => { const v = new DataView(new ArrayBuffer(8)); v.setFloat64(0, x); return v.getBigUint64(0); };
const same = (a, b) => assert.equal(bitsOf(a), bitsOf(b));
// Table rows of the wrapper: member, module name, fields, shape. Read from the source, not retyped.
const members = [...source.matchAll(/\["(\w+)", "(\w+)", "([^"]*)", "(\w+)"\]/g)].map(x => ({member: x[1], name: x[2], fields: x[3].split(' '), shape: x[4]}));
const byName = new Map(members.map(x => [x.name, x]));
const rows = read(new URL('../../tests/data/uncertain_reference.tsv', import.meta.url), 'utf8').split('\n').filter(l => l && !l.startsWith('#')).map(l => l.split('\t'));
const nums = text => text.split(';').map(Number);
const close = (a, b, tol) => Math.abs(a - b) <= tol * (1 + Math.abs(b));

/** Arguments of a member from a flat value list; `lead` fills the exact argument. */
function build(entry, flat, devs, lead) {
  let k = 0;
  const next = () => rec(flat[k], devs[k++]);
  return entry.fields.map(field => {
    const [label, encoding] = field.split(':');
    if (['polarization', 'pairs', 'order'].includes(label)) return lead;
    if (encoding === 'c') return {re: next(), im: next()};
    if (encoding === 'l') return {index: {re: next(), im: next()}, thickness: next()};
    return next();
  });
}
const plainArgs = args => args.map(a => a !== null && typeof a === 'object' ? (a.index ? {index: {re: a.index.re.value, im: a.index.im.value}, thickness: a.thickness.value} : {re: a.re.value, im: a.im.value}) : (typeof a === 'object' ? a : a)).map((a, i) => a?.value ?? a);
const outputs = (entry, result) => entry.shape === 'scalar' ? [result.value] : entry.shape === 'complex' ? [result.value.re, result.value.im] : result.value;
const sigmas = (entry, result) => entry.shape === 'scalar' ? [result.stdDev] : entry.shape === 'complex' ? [result.stdDev.re, result.stdDev.im] : result.stdDev;
const gradients = (entry, result) => entry.shape === 'scalar' ? [result.gradient] : entry.shape === 'complex' ? [result.gradient.re, result.gradient.im] : result.gradient;
const leads = {S: [[0]], P: [[1]]};

test('Plain calls do not change', () => {
  assert.equal(m.f64.brewsterAngle(1, 1.5), Math.atan(1.5));
  assert.equal(typeof m.f64.brewsterAngle(1, 1.5), 'number');
  assert.deepEqual(Object.keys(m.f64.normalIndex({re: 1.5, im: 0}, 0.3)), ['re', 'im']);
  assert.throws(() => m.f64.brewsterAngle(1), error => error instanceof ThinfilmError && error.code === 'bad_call' && error.message === 'bad_call: invalid arguments for brewster_angle');
  assert.throws(() => m.f64.brewsterAngle('a', 1.5), error => error.code === 'bad_call' && error.reason === 'invalid arguments');
  assert.throws(() => m.f64.brewsterAngle(-1, 1.5), error => error.code === 'invalid_input' && error.input === 'incident');
  assert.deepEqual(m.f64.ellipsometricAngles({re: 1, im: 0.5}, {re: 0.5, im: 0.1}).length, 2);
});

test('Uncertain calls agree with the reference', () => {
  let checked = 0;
  for (const row of rows) {
    const [name, component, pol, values, stds, rho, gradient, sd] = row;
    if (Number(rho) !== 0 || !byName.has(name)) continue;
    const entry = byName.get(name);
    const flat = nums(values), devs = nums(stds), expected = nums(gradient), k = Number(component);
    const candidates = entry.fields.some(f => f.startsWith('pairs')) ? Array.from({length: 40}, (_, i) => [i + 1])
      : entry.fields.some(f => f.startsWith('order')) ? Array.from({length: 6}, (_, i) => [i + 1]) : leads[pol];
    let ok = false;
    for (const lead of candidates) {
      let result;
      try { result = m.f64[entry.member](...build(entry, flat, devs, lead[0])); } catch { continue; }
      const grad = gradients(entry, result)[k];
      if (!grad || !grad.every((g, i) => close(g, expected[i], 1e-9))) continue;
      assert.ok(close(sigmas(entry, result)[k], Number(sd), 1e-9), `${name} stdDev`);
      const plain = m.f64[entry.member](...build(entry, flat, devs.map(() => 0), lead[0]).map(a => strip(a)));
      const plainValues = entry.shape === 'scalar' ? [plain] : entry.shape === 'complex' ? [plain.re, plain.im] : plain;
      same(outputs(entry, result)[k], plainValues[k]);
      ok = true;
      break;
    }
    assert.ok(ok, `${name} component ${k} agrees with the reference`);
    checked++;
  }
  assert.equal(checked, rows.filter(r => Number(r[5]) === 0).length);
});

/** Replace records by their nominal values. */
function strip(a) {
  if (a === null || typeof a !== 'object') return a;
  if ('value' in a) return a.value;
  return Object.fromEntries(Object.entries(a).map(([key, v]) => [key, strip(v)]));
}

test('Records mix with plain numbers', () => {
  const mixed = m.f64.fresnelReflection(0, {re: rec(1, 0.01), im: 0}, {re: 1.5, im: 0}, 0.3);
  const full = m.f64.fresnelReflection(0, {re: rec(1, 0.01), im: rec(0, 0)}, {re: rec(1.5, 0), im: rec(0, 0)}, rec(0.3, 0));
  assert.deepEqual(mixed, full);
  const exact = m.f64.brewsterAngle(rec(1, 0), rec(1.5, 0));
  assert.equal(exact.stdDev, 0);
  same(exact.value, m.f64.brewsterAngle(1, 1.5));
  assert.deepEqual(exact.warnings, []);
  assert.deepEqual(exact.unavailable, {});
});

test('Invalid uncertain input gives an error', () => {
  class Uncertain { constructor() { this.nominal = 1; } }
  assert.throws(() => m.f64.brewsterAngle(new Uncertain(), 1.5), error => error instanceof ThinfilmError && /Uncertain object/.test(error.message) && /correlations/.test(error.message));
  assert.throws(() => m.f64.normalIndex({re: new Uncertain(), im: 0}, 0.3), /Uncertain object/);
  for (const bad of [-1, Infinity, NaN, -Infinity]) {
    assert.throws(() => m.f64.brewsterAngle(rec(1, bad), 1.5), error => error.code === 'bad_std_dev' && /stdDev/.test(error.message));
  }
  assert.throws(() => m.f64.brewsterAngle(rec(1, undefined), 1.5), /stdDev/);
  assert.throws(() => m.f64.brewsterAngle(rec(-1, 0.1), 1.5), error => error.code === 'invalid_input');
  assert.throws(() => m.f64.brewsterAngle(1, 1.5, 2), /invalid arguments/);
  assert.throws(() => m.f64.fresnelReflection(rec(0, 0.1), {re: 1, im: 0}, {re: 1.5, im: 0}, 0.3), /polarization must be a plain number/);
});

test('Near a limit or corner gives a warning', () => {
  const warn = mock.method(console, 'warn', () => {});
  try {
    const result = m.f64.brewsterAngle(rec(0.001, 0.1), 1.5);
    assert.ok(Number.isFinite(result.value) && Number.isFinite(result.stdDev));
    assert.equal(result.warnings.length, 1);
    assert.equal(result.warnings[0].kind, 'near_limit');
    assert.equal(result.warnings[0].input, 'incident');
    assert.equal(warn.mock.callCount(), 1);
    const far = m.f64.brewsterAngle(rec(1, 0.001), 1.5);
    assert.deepEqual(far.warnings, []);
    assert.equal(warn.mock.callCount(), 1);
    const corner = m.f64.rhoFromAngles(rec(0, 0.001), rec(1, 0.001));
    assert.ok(corner.warnings.some(w => w.kind === 'near_limit' && w.input === 'psi'));
  } finally {
    warn.mock.restore();
  }
});

test('A jump makes an output unavailable', () => {
  const result = m.f64.ellipsometricAngles(cx(-1, 0, 0.001), cx(1, 0, 0.001));
  assert.ok(Number.isFinite(result.value[0]) && result.stdDev[0] > 0);
  assert.equal(result.value[1], null);
  assert.equal(result.stdDev[1], null);
  assert.equal(result.gradient[1], null);
  assert.match(result.unavailable['1'], /^unavailable/);
  assert.ok(!('0' in result.unavailable));
  // The same point with exact inputs has no seam near it: both outputs are normal.
  const exact = m.f64.ellipsometricAngles(cx(-1, 0, 0), cx(1, 0, 0));
  assert.deepEqual(exact.unavailable, {});
});

test('Types and pages show the plain call first', () => {
  const types = read(new URL('../js/thinfilm.d.ts', import.meta.url), 'utf8');
  const plain = types.indexOf('brewsterAngle(incident: number, transmitted: number): number;');
  const uncertain = types.indexOf('brewsterAngle(incident: number | Measured, transmitted: number | Measured): UncertainResult');
  assert.ok(plain >= 0 && uncertain > plain, 'plain overload first');
  for (const file of ['../js/README.md', '../../docs/wasm.md']) {
    const text = read(new URL(file, import.meta.url), 'utf8');
    const section = text.search(/^#+ .*[Uu]ncertaint/m);
    assert.ok(section > 0, `${file} has an uncertainty section`);
    const before = text.slice(0, section), after = text.slice(section);
    assert.doesNotMatch(before, /uncertain|stdDev/i, `${file}: no word about uncertainty before the section`);
    assert.match(after, /Plain calls do not change/);
    assert.match(after, /independent/);
    assert.match(after, /gradient/);
    assert.match(after, /stdDev/);
    assert.match(after, /brewsterAngle\(1\.0, 1\.5\)/);
  }
});
