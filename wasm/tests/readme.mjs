// The npm page wasm/js/README.md: its Node example runs on the built package, sections and links are checked.
// Run: node --test wasm/tests/readme.mjs (after the WebAssembly build step of tools/gate.sh)
import assert from 'node:assert/strict';
import {execFileSync} from 'node:child_process';
import {cpSync, existsSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync} from 'node:fs';
import {tmpdir} from 'node:os';
import {join} from 'node:path';
import {test} from 'node:test';
import {fileURLToPath} from 'node:url';

const root = fileURLToPath(new URL('../..', import.meta.url));
const pkgDir = join(root, 'wasm', 'js');
const SECTIONS = ['# @ricemath/thinfilm, for JavaScript and TypeScript', '## Install', '## Quick start', '## Functions', '## Errors', '## Number types', '## Uncertainty', '## Accuracy', '## Release notes', '## Help', '## Technical notes'];
const APP = '{"name": "app", "private": true, "type": "module"}\n';

/** Headings of level 1 and 2 outside code blocks. */
function headings(text) {
  let inCode = false;
  const out = [];
  for (const line of text.split('\n')) {
    if (line.startsWith('```')) inCode = !inCode;
    else if (!inCode && /^#{1,2} /.test(line)) out.push(line);
  }
  return out;
}

/** Names the first line that names the old repository, or null. */
function oldNameLine(text) {
  const lines = text.split('\n');
  const hit = lines.findIndex(line => line.includes('ricemath-thinfilm-rust'));
  return hit < 0 ? null : `line ${hit + 1}: ${lines[hit]}`;
}

/** Every link target in the text that does not start with https:// or #. */
function badLinks(text) {
  const bad = [];
  text.split('\n').forEach((line, i) => {
    for (const m of line.matchAll(/\]\(([^)\s]*)\)/g)) {
      if (!m[1].startsWith('https://') && !m[1].startsWith('#')) bad.push(`line ${i + 1}: ${m[1]}`);
    }
    for (const m of line.matchAll(/\bhttp:\/\/\S+/g)) bad.push(`line ${i + 1}: ${m[0]}`);
  });
  return bad;
}

const readme = readFileSync(join(pkgDir, 'README.md'), 'utf8');

/** Runs the code in a temp app that has the built package; returns what it printed. */
function runInApp(code) {
  const wasm = [join(root, 'target', 'wasm', 'thinfilm.wasm'), join(pkgDir, 'thinfilm.wasm')].find(existsSync);
  assert.ok(wasm, 'built thinfilm.wasm is missing: run the WebAssembly build step first');
  const tmp = mkdtempSync(join(tmpdir(), 'thinfilm-readme-'));
  try {
    const dir = join(tmp, 'node_modules', '@ricemath', 'thinfilm');
    mkdirSync(dir, {recursive: true});
    for (const f of ['package.json', 'thinfilm.js', 'thinfilm.d.ts', 'forms.js', 'forms.d.ts']) cpSync(join(pkgDir, f), join(dir, f));
    cpSync(wasm, join(dir, 'thinfilm.wasm'));
    writeFileSync(join(tmp, 'package.json'), APP);
    writeFileSync(join(tmp, 'example.mjs'), code);
    return execFileSync(process.execPath, ['example.mjs'], {cwd: tmp, encoding: 'utf8'});
  } finally {
    rmSync(tmp, {recursive: true, force: true});
  }
}

test('the Node quick start runs on the built package and prints its commented output', () => {
  const after = readme.split('\n### Node\n')[1];
  assert.ok(after, 'section "### Node" is missing');
  const block = /```js\n([\s\S]*?)```/.exec(after)?.[1];
  assert.ok(block, 'no js code block in "### Node"');
  const expected = block.split('\n').filter(l => l.includes('// ')).map(l => l.slice(l.lastIndexOf('// ') + 3).trim());
  assert.ok(expected.length >= 3, 'the example needs expected output in comments');
  assert.deepEqual(runInApp(block).split('\n').filter(Boolean).map(l => l.trim()), expected);
});

test('every function section has one example that prints the block after it', () => {
  const names = [...readme.matchAll(/^### `(\w+)`$/gm)].map(x => x[1]);
  assert.ok(names.length >= 58, `only ${names.length} function sections`);
  const parts = readme.split(/^### `(\w+)`$/m);
  for (let i = 1; i < parts.length; i += 2) {
    const text = parts[i + 1];
    const ex = /^ {2}```js\n([\s\S]*?)^ {2}```\n\n {2}```text\n([\s\S]*?)^ {2}```\n/m.exec(text);
    assert.ok(ex, `${parts[i]}: no example with a result block`);
    const strip = t => t.split('\n').map(l => l.slice(2)).join('\n');
    const code = `import {load} from '@ricemath/thinfilm';\nconst m = await load();\n${strip(ex[1])}`;
    assert.equal(runInApp(code), strip(ex[2]), `${parts[i]}: printed result differs from the page`);
    assert.ok(/\*\*In plain words:\*\*/.test(text) && /\*\*Method:\*\*/.test(text) && /\*\*Errors:\*\*/.test(text), `${parts[i]}: a part is missing`);
  }
});

test('the sections are in the order of the row', () => {
  assert.deepEqual(headings(readme), SECTIONS);
});

test('every link starts with https://', () => {
  assert.deepEqual(badLinks(readme), []);
  assert.ok(readme.includes('https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/wasm.md'));
});

test('no line names ricemath-thinfilm-rust, and a line that does fails with its number', () => {
  assert.equal(oldNameLine(readme), null, 'wasm/js/README.md names ricemath-thinfilm-rust');
  assert.equal(oldNameLine('a\nsee ricemath-thinfilm-rust\n'), 'line 2: see ricemath-thinfilm-rust');
  assert.deepEqual(badLinks('x\n[a](docs/x.md)'), ['line 2: docs/x.md']);
});
