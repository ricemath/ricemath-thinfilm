// Execute the user-page programs through the packaged wrapper and check page coverage.
// Run: node --test wasm/tests/readme.mjs after the WebAssembly build.
import assert from 'node:assert/strict';
import {execFileSync} from 'node:child_process';
import {cpSync, existsSync, mkdirSync, mkdtempSync, readFileSync, writeFileSync} from 'node:fs';
import {tmpdir} from 'node:os';
import {join} from 'node:path';
import {test} from 'node:test';
import {fileURLToPath} from 'node:url';

const root = fileURLToPath(new URL('../..', import.meta.url));
const pkgDir = join(root, 'wasm/js');
const readme = readFileSync(join(pkgDir, 'README.md'), 'utf8');
const declarations = readFileSync(join(pkgDir, 'thinfilm.d.ts'), 'utf8');
const methods = [...declarations.matchAll(/^  (\w+)\([^\n]*;/gm)].map(m => m[1]).filter(n => n !== 'constructor');
const blocks = [...readme.matchAll(/```(js|ts)\n([\s\S]*?)```\n\n```text\n([\s\S]*?)```/g)];

test('Given the API, when reading Functions, then every member has a full section and checked example', () => {
  for (const name of ['load', ...methods]) {
    const section = readme.split(`\n### ${name}\n`)[1]?.split(/\n###? /)[0];
    assert.ok(section, `missing section: ${name}`);
    for (const label of ['In plain words', 'Call', 'Inputs', 'Result', 'Errors', 'Example', 'Method']) {
      assert.ok(section.includes(`**${label}:**`), `${name}: missing ${label}`);
    }
    assert.match(section, /\| Name \| Type \| Unit \| Meaning \| Limits \|/);
    assert.match(section, /```(?:js|ts)\n[\s\S]*?```\n\n```text\n/);
    assert.ok(readme.includes(`](#${name.toLowerCase()})`), `no index link: ${name}`);
  }
});

test('Given the page, when read in order, then install and quick start precede complete user sections', () => {
  const headings = readme.match(/^## .+$/gm);
  assert.deepEqual(headings, ['## Install', '## Quick start', '## Functions', '## Errors', '## Number types', '## Accuracy', '## Release notes', '## Help', '## Technical notes']);
  assert.match(readme, /^# @ricemath\/thinfilm, for JavaScript and TypeScript\n\n\*\*Languages:\*\*/);
  assert.ok(readme.trimEnd().endsWith('<!-- user-page -->'));
  assert.ok(!readme.includes('ricemath-thinfilm-rust'), 'the page must use the current repository name');
  for (const [, target] of readme.matchAll(/\]\(([^)\s]+)\)/g)) {
    assert.ok(target.startsWith('#') || target.startsWith('https://'), target);
  }
});

test('Given every page example, when run through the binding, then its printed output matches', () => {
  assert.ok(blocks.length >= methods.length + 4, 'an example is missing its output block');
  const allCodeBlocks = [...readme.matchAll(/```(?:js|ts)\n/g)];
  assert.equal(blocks.length, allCodeBlocks.length, 'every example must have expected output');
  const wasm = [join(root, 'target/wasm/thinfilm.wasm'), join(pkgDir, 'thinfilm.wasm')].find(existsSync);
  assert.ok(wasm, 'build the WebAssembly module first');
  const tmp = mkdtempSync(join(tmpdir(), 'thinfilm-user-page-'));
  const dir = join(tmp, 'node_modules/@ricemath/thinfilm');
  mkdirSync(dir, {recursive: true});
  for (const file of ['package.json', 'thinfilm.js', 'thinfilm.d.ts']) cpSync(join(pkgDir, file), join(dir, file));
  cpSync(wasm, join(dir, 'thinfilm.wasm'));
  writeFileSync(join(tmp, 'package.json'), '{"private":true,"type":"module"}\n');
  // Replay the browser asset request locally; keep its real load(bytes) call.
  const browser = `globalThis.fetch = async url => {\n  if (url !== '/assets/thinfilm.wasm') throw new Error('unexpected asset');\n  const {readFile} = await import('node:fs/promises');\n  const bytes = await readFile(${JSON.stringify(join(dir, 'thinfilm.wasm'))});\n  return new Response(bytes);\n};\n`;
  const programs = blocks.map(([, language, source, expected], index) => {
    assert.ok(language === 'js' || language === 'ts');
    return `{\n${source.includes("fetch('/assets/") ? browser : ''}${source.replace(/^import \{load(?:, ThinfilmError)?\} from '@ricemath\/thinfilm';\n/gm, '')}\n}\n` +
      `console.log(${JSON.stringify(`END EXAMPLE ${index}`)});\n`;
  });
  // Compile the TypeScript blocks as well as executing them; stripping alone cannot check types.
  const typed = blocks.filter(([, language]) => language === 'ts').map(([, , source]) => source);
  for (const [index, source] of typed.entries()) {
    const file = join(tmp, `types-${index}.ts`);
    writeFileSync(file, source);
    execFileSync('tsc', ['--noEmit', '--strict', '--module', 'nodenext', '--moduleResolution', 'nodenext', '--target', 'es2022', file], {cwd: tmp, encoding: 'utf8', timeout: 30000});
  }
  const program = "import {load, ThinfilmError} from '@ricemath/thinfilm';\n" + programs.join('\n');
  writeFileSync(join(tmp, 'examples.ts'), program);
  const actual = execFileSync(process.execPath, ['--experimental-strip-types', 'examples.ts'], {cwd: tmp, encoding: 'utf8', timeout: 30000});
  const expected = blocks.map(([, , , output], index) => output + `END EXAMPLE ${index}\n`).join('');
  assert.equal(actual, expected);
});
