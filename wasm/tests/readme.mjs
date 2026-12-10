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
const SECTIONS = ['# @ricemath/thinfilm', '## Install', '## Example (Node)', '## Example (browser)', '## Functions', '## Errors', '## Numbers and accuracy', '## Documentation', '## Licence'];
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

/** Every link target in the text that does not start with https://. */
function badLinks(text) {
  const bad = [];
  text.split('\n').forEach((line, i) => {
    for (const m of line.matchAll(/\]\(([^)\s]*)\)/g)) {
      if (!m[1].startsWith('https://')) bad.push(`line ${i + 1}: ${m[1]}`);
    }
    for (const m of line.matchAll(/\bhttp:\/\/\S+/g)) bad.push(`line ${i + 1}: ${m[0]}`);
  });
  return bad;
}

const readme = readFileSync(join(pkgDir, 'README.md'), 'utf8');

test('the first Node example runs on the built package and prints its commented output', () => {
  const after = readme.split('\n## Example (Node)\n')[1];
  assert.ok(after, 'section "## Example (Node)" is missing');
  const block = /```js\n([\s\S]*?)```/.exec(after)?.[1];
  assert.ok(block, 'no js code block in "## Example (Node)"');
  const expected = block.split('\n').filter(l => l.includes('// ')).map(l => l.slice(l.lastIndexOf('// ') + 3).trim());
  assert.ok(expected.length >= 3, 'the example needs expected output in comments');

  const wasm = [join(root, 'target', 'wasm', 'thinfilm.wasm'), join(pkgDir, 'thinfilm.wasm')].find(existsSync);
  assert.ok(wasm, 'built thinfilm.wasm is missing: run the WebAssembly build step first');
  const tmp = mkdtempSync(join(tmpdir(), 'thinfilm-readme-'));
  try {
    const dir = join(tmp, 'node_modules', '@ricemath', 'thinfilm');
    mkdirSync(dir, {recursive: true});
    for (const f of ['package.json', 'thinfilm.js', 'thinfilm.d.ts']) cpSync(join(pkgDir, f), join(dir, f));
    cpSync(wasm, join(dir, 'thinfilm.wasm'));
    writeFileSync(join(tmp, 'package.json'), APP);
    writeFileSync(join(tmp, 'example.mjs'), block);
    const out = execFileSync(process.execPath, ['example.mjs'], {cwd: tmp, encoding: 'utf8'});
    assert.deepEqual(out.split('\n').filter(Boolean).map(l => l.trim()), expected);
  } finally {
    rmSync(tmp, {recursive: true, force: true});
  }
});

test('the sections are in the order of the row', () => {
  assert.deepEqual(headings(readme), SECTIONS);
});

test('every link starts with https://', () => {
  assert.deepEqual(badLinks(readme), []);
  assert.ok(readme.includes('https://github.com/ricemath/ricemath-thinfilm/blob/HEAD/docs/wasm.md'));
});

test('no line names ricemath-thinfilm-rust, and a line that does fails with its number', () => {
  assert.equal(oldNameLine(readme), null, 'wasm/js/README.md names ricemath-thinfilm-rust');
  assert.equal(oldNameLine('a\nsee ricemath-thinfilm-rust\n'), 'line 2: see ricemath-thinfilm-rust');
  assert.deepEqual(badLinks('x\n[a](docs/x.md)'), ['line 2: docs/x.md']);
});
