// The npm package @ricemath/thinfilm: pack, install offline, load() with and without bytes.
// Run: node --test wasm/tests/package.mjs (RICEMATH_THINFILM_RESULTS may name fixture_results.tsv)
import assert from 'node:assert/strict';
import {execFileSync} from 'node:child_process';
import {existsSync, mkdtempSync, readFileSync, rmSync, writeFileSync} from 'node:fs';
import {tmpdir} from 'node:os';
import {join} from 'node:path';
import {test} from 'node:test';
import {fileURLToPath} from 'node:url';

const root = fileURLToPath(new URL('../..', import.meta.url));
const pkgDir = join(root, 'wasm', 'js');
const run = (cmd, args, cwd) => execFileSync(cmd, args, {cwd, encoding: 'utf8', stdio: ['ignore', 'pipe', 'inherit']});

// The child imports the package by name, so the "exports" map is used, and checks one row.
const CHECK = `import {readFileSync} from 'node:fs';
import {createRequire} from 'node:module';
import {load} from '@ricemath/thinfilm';
const [type, index, args, expected] = JSON.parse(process.argv[2]);
const view = new DataView(new ArrayBuffer(8));
const bits = v => { view.setFloat64(0, v, true); return view.getBigUint64(0, true).toString(16).padStart(16, '0'); };
const decode = t => t === '-' ? [] : t.split(';').map(h => { view.setBigUint64(0, BigInt('0x' + h), true); return view.getFloat64(0, true); });
const encode = vs => vs.length ? vs.map(bits).join(';') : '-';
const wasm = createRequire(import.meta.url).resolve('@ricemath/thinfilm').replace(/thinfilm\\.js$/, 'thinfilm.wasm');
const out = [];
for (const m of [await load(), await load(readFileSync(wasm))]) {
  out.push(encode(m[type].call(m.functionNames[index], decode(args))) === expected);
}
console.log(JSON.stringify(out));
`;

/** First fixture row that returns values without an error. */
function fixtureRow() {
  let file = process.env.RICEMATH_THINFILM_RESULTS ?? join(root, 'target', 'wasm', 'fixture_results.tsv');
  let text;
  if (existsSync(file)) text = readFileSync(file, 'utf8');
  else {
    text = run('cargo', ['run', '--offline', '--locked', '--quiet', '-p', 'ricemath-thinfilm-wasm', '--example', 'fixture_results'], root);
    file = 'cargo run --example fixture_results';
  }
  for (const line of text.split('\n')) {
    const [tag, type, number, , args, expected, status] = line.split('\t');
    if (tag === 'R' && type === 'f64' && status === '0' && expected !== '-') return [type, Number(number), args, expected];
  }
  throw new Error(`no f64 row with status 0 in ${file}`);
}

test('npm pack tarball installs offline and load() works with and without bytes', () => {
  // Output of wasm/build-npm.sh: the module and the licence files next to thinfilm.js.
  run('bash', [join(root, 'wasm', 'build-npm.sh'), '--offline', '--locked', '--quiet'], root);
  const manifest = JSON.parse(readFileSync(join(pkgDir, 'package.json'), 'utf8'));
  for (const f of manifest.files) assert.ok(existsSync(join(pkgDir, f)), `missing ${f}`);
  assert.ok(!('private' in manifest), 'package.json must not be private');
  const cargoVersion = /^version\s*=\s*"([^"]+)"/m.exec(readFileSync(join(root, 'Cargo.toml'), 'utf8'))?.[1];
  assert.equal(manifest.version, cargoVersion);

  const tmp = mkdtempSync(join(tmpdir(), 'thinfilm-npm-'));
  try {
    const cache = join(tmp, 'cache');
    const [packed] = JSON.parse(run('npm', ['pack', '--json', '--pack-destination', tmp, '--cache', cache], pkgDir));
    const listed = packed.files.map(f => f.path).sort();
    assert.ok(listed.includes('thinfilm.wasm'), 'tarball must hold thinfilm.wasm');
    const allowed = new Set([...manifest.files, 'package.json']);
    for (const f of listed) assert.ok(allowed.has(f), `file outside "files": ${f}`);
    assert.deepEqual(listed, [...allowed].sort());
    console.log(`npm pack files: ${listed.join(' ')}`);

    const app = join(tmp, 'app');
    run('mkdir', [app], tmp);
    writeFileSync(join(app, 'package.json'), '{"name": "app", "private": true, "type": "module"}\n');
    run('npm', ['install', '--offline', '--no-audit', '--no-fund', '--no-package-lock', '--cache', cache, join(tmp, packed.filename)], app);
    writeFileSync(join(app, 'check.mjs'), CHECK);
    const result = JSON.parse(run(process.execPath, ['check.mjs', JSON.stringify(fixtureRow())], app));
    assert.deepEqual(result, [true, true], 'load() and load(bytes) must give the recorded bits');
  } finally {
    rmSync(tmp, {recursive: true, force: true});
  }
});
