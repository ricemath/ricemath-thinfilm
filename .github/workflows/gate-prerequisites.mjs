// Exercise the gate with isolated prerequisites before any build can run.
import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { mkdtempSync, mkdirSync, readFileSync, rmSync, symlinkSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import test from 'node:test';

const gate = fileURLToPath(new URL('../../tools/gate.sh', import.meta.url));
const source = readFileSync(gate, 'utf8');
const tools = ['c++', 'cargo', 'cc', 'clang-tidy', 'cppcheck', 'g++', 'gcc', 'go',
  'gofmt', 'gofumpt', 'goimports', 'golangci-lint', 'mh_lint', 'mh_metric', 'mh_style',
  'mkoctfile', 'node', 'octave', 'perl', 'perlcritic', 'perltidy', 'podchecker', 'prove',
  'python3', 'ruff', 'rustup', 'staticcheck', 'tsc', 'eslint', 'prettier',
  'qemu-aarch64', 'aarch64-linux-gnu-gcc', 'gprbuild', 'gprls', 'gnatformat',
  'gnatcheck', 'gnatprove', 'gfortran', 'cobc', 'maturin', 'R', 'Rscript',
  'x86_64-w64-mingw32-gcc', 'wine', 'java', 'javac', 'javadoc', 'jar', 'dotnet',
  'kotlinc', 'php', 'swift', 'bash', 'sh', 'dirname', 'readlink', 'git', 'find',
  'sort', 'grep', 'sed', 'awk', 'head', 'tail', 'cut', 'tee', 'cat', 'cmp', 'diff',
  'mkdir', 'mktemp', 'cp', 'mv', 'ln', 'tar', 'gzip', 'env', 'pkg-config', 'make', 'rustc', 'nm'];
const targets = ['thumbv7em-none-eabihf', 'wasm32-unknown-unknown',
  'aarch64-unknown-linux-gnu', 'x86_64-pc-windows-gnu'];

function sandbox(t) {
  const dir = mkdtempSync(join(tmpdir(), 'thinfilm-gate-'));
  t.after(() => rmSync(dir, { recursive: true, force: true }));
  return dir;
}

function runGate(t, { missing, target, rustupFails, module, component, reviewBase } = {}) {
  const home = sandbox(t);
  const bin = join(home, 'bin');
  mkdirSync(bin);
  for (const tool of tools) {
    if ([missing].flat().includes(tool)) continue;
    let body = 'exit 0';
    if (tool === 'cargo') body = `
if [ "$2" = --version ]; then
  if [ "$1" = '${component ?? ''}' ]; then exit 9; fi
  exit 0
fi
echo 'unexpected cargo invocation' >&2
exit 73`;
    if (tool === 'rustup') body = rustupFails ? 'exit 9' :
      `printf '%s\\n' ${targets.filter((name) => name !== target).join(' ')}`;
    if (['perl', 'python3', 'Rscript', 'gprls', 'php'].includes(tool)) body = module ?
      `case "$*" in *'${module}'*) exit 9;; esac\nexit 0` : 'exit 0';
    writeFileSync(join(bin, tool), `#!/bin/bash\n${body}\n`, { mode: 0o755 });
  }
  const jsTools = join(home, 'js-tools');
  for (const name of ['@types/node', 'typescript-eslint']) {
    if (name !== module) mkdirSync(join(jsTools, 'node_modules', name), { recursive: true });
  }
  return spawnSync('/bin/bash', [gate], {
    env: { HOME: home, PATH: bin, RICEMATH_JS_TOOLS: jsTools, ...(reviewBase ? { SKYBUILD_REVIEW_BASE: reviewBase } : {}) },
    encoding: 'utf8', timeout: 5000,
  });
}

function failsEarly(result, message) {
  assert.ifError(result.error);
  assert.equal(result.status, 1, result.stdout + result.stderr);
  assert.ok(result.stderr.includes(`MISSING TOOL: ${message}`), result.stderr);
  assert.doesNotMatch(result.stdout + result.stderr, /SKIPPED|GATE GREEN|unexpected cargo invocation/);
}

test('all prerequisites present allow the gate to reach cargo checks', (t) => {
  const result = runGate(t);
  assert.ifError(result.error);
  assert.equal(result.status, 73, result.stdout + result.stderr);
  assert.match(result.stderr, /unexpected cargo invocation/);
  assert.doesNotMatch(result.stdout + result.stderr, /gate: ERROR:|SKIPPED|GATE GREEN/);
});

test('standalone maturin executable needs no Python module', (t) => {
  // Given the executable, when its Python import fails, then builds remain reachable.
  const result = runGate(t, { module: 'maturin' });
  assert.ifError(result.error);
  assert.equal(result.status, 73, result.stdout + result.stderr);
  assert.match(result.stderr, /unexpected cargo invocation/);
  assert.doesNotMatch(result.stderr, /MISSING TOOL:/);
});

for (const outcome of ['success', 'missing', 'build failure', 'install failure']) {
  test(`source archive with standalone maturin: ${outcome}`, (t) => {
    // Exercise archive extraction, builder selection and failure propagation without compiling Rust.
    const dir = sandbox(t);
    const bin = join(dir, 'bin');
    const packageDir = join(dir, 'package');
    const trace = join(dir, 'trace');
    mkdirSync(bin);
    mkdirSync(join(packageDir, 'vendor/generated/num-core'), { recursive: true });
    writeFileSync(join(packageDir, 'vendor/generated/num-core/Cargo.toml'), '# source marker\n');
    writeFileSync(join(packageDir, 'pyproject.toml'), '# source marker\n');
    writeFileSync(join(dir, 'results.tsv'), '');
    const archived = spawnSync('/bin/tar', ['-czf', join(dir, 'pyrmaththinfilm-test.tar.gz'), '-C', dir, 'package']);
    assert.equal(archived.status, 0, String(archived.stderr));
    for (const utility of ['dirname', 'basename', 'mktemp', 'find', 'head', 'mkdir', 'tar', 'gzip']) {
      symlinkSync(`/usr/bin/${utility}`, join(bin, utility));
    }
    writeFileSync(join(bin, 'python3'), `#!/bin/bash
if [ "$1" = -m ] && [ "$2" = venv ]; then
  /bin/mkdir -p "$4/bin"
  /bin/cp "$0" "$4/bin/python"
elif [ "$1" = -c ]; then
  case "$2" in
    *'import maturin'*) exit 9;;
    *'find_spec'*) printf '%s\\n' '${dir}/site';;
  esac
elif [ "$2" = pip ]; then
  case "$*" in
    *--no-index*--no-deps*|*--no-deps*--no-index*) ;;
    *) exit 8;;
  esac
  [ -f "\${@: -1}" ] || exit 8
  printf 'install\\n' >> '${trace}'
  exit ${outcome === 'install failure' ? 7 : 0}
elif [ "$2" = pytest ]; then
  printf 'replay\\n' >> '${trace}'
fi
`, { mode: 0o755 });
    if (outcome !== 'missing') writeFileSync(join(bin, 'maturin'), `#!/bin/bash
[ -f pyproject.toml ] && [ -f vendor/generated/num-core/Cargo.toml ] || exit 8
[ "$PWD" != '${packageDir}' ] && [ "$CARGO_NET_OFFLINE" = true ] || exit 8
[ "$1" = build ] && [ -x "$5" ] || exit 8
printf 'build\\n' >> '${trace}'
${outcome === 'build failure' ? 'exit 6' : '/bin/mkdir -p "$7"\nprintf wheel > "$7/package.whl"'}
`, { mode: 0o755 });
    const script = join(root, 'tools/python/sdist_install_check.sh');
    const result = spawnSync('/bin/bash', [script, dir, join(dir, 'results.tsv')], {
      env: { HOME: dir, PATH: bin, TMPDIR: dir }, encoding: 'utf8', timeout: 5000,
    });
    assert.ifError(result.error);
    if (outcome === 'missing') {
      failsEarly(result, 'maturin');
    } else {
      assert.equal(result.status, outcome === 'success' ? 0 : outcome === 'build failure' ? 6 : 7,
        result.stdout + result.stderr);
      assert.equal(readFileSync(trace, 'utf8'), outcome === 'success' ? 'build\ninstall\nreplay\n' :
        outcome === 'build failure' ? 'build\n' : 'build\ninstall\n');
    }
  });
}

for (const tool of tools) {
  test(`missing tool ${tool} fails before cargo`, (t) => {
    failsEarly(runGate(t, { missing: tool }), tool);
  });
}
for (const target of targets) {
  test(`missing target ${target} fails before cargo`, (t) => {
    failsEarly(runGate(t, { target }),
      target);
  });
}
test('rustup failure is reported before cargo', (t) => {
  failsEarly(runGate(t, { rustupFails: true }), 'rustup target list --installed');
});
for (const module of ['FFI::Platypus', 'Test2::V0', 'pytest', 'pip', 'venv', 'testthat', 'codetools', 'aunit', 'ffi', '@types/node', 'typescript-eslint']) {
  test(`missing module ${module} fails before builds`, (t) => {
    failsEarly(runGate(t, { module }), module === 'aunit' ? 'AUnit' : module === 'ffi' ? 'PHP ffi' : module);
  });
}
for (const [component, name] of [['fmt', 'rustfmt'], ['clippy', 'clippy']]) {
  test(`missing Rust component ${name} fails before builds`, (t) => {
    failsEarly(runGate(t, { component }), name);
  });
}

test('gate has no missing-tool skip paths', () => {
  assert.doesNotMatch(source, /SKIPPED:/);
  assert.doesNotMatch(source, /\bhave(?:_go)?\b|CGO_ENABLED=0 go test/);
});

test('preflight reports multiple missing tools in one run', (t) => {
  const result = runGate(t, { missing: ['gcc', 'node'] });
  failsEarly(result, 'gcc');
  assert.match(result.stderr, /MISSING TOOL: node/);
});

test('review shortcut cannot bypass missing prerequisites', (t) => {
  failsEarly(runGate(t, { missing: 'gcc', reviewBase: 'HEAD' }), 'gcc');
});

test('language gates do not skip missing tools', () => {
  for (const path of ['kotlin/gate.sh', 'php/gate.sh', 'swift/gate.sh', 'vb/gate.sh',
    'tools/gate.d/10-language-functions.sh', 'tools/gate.d/12-number-forms.sh',
    'tools/gate.d/20-lint-script.sh', 'tools/python/sdist_install_check.sh']) {
    const text = readFileSync(new URL(`../../${path}`, import.meta.url), 'utf8');
    assert.doesNotMatch(text, /SKIPPED:/, path);
  }
});

for (const [folder, tool] of [['kotlin', 'kotlinc'], ['php', 'php'], ['swift', 'swift'], ['vb', 'dotnet']]) {
  test(`${folder} gate fails when ${tool} is missing`, (t) => {
    const dir = sandbox(t);
    for (const utility of ['dirname', 'readlink']) {
      symlinkSync(`/usr/bin/${utility}`, join(dir, utility));
    }
    const script = fileURLToPath(new URL(`../../${folder}/gate.sh`, import.meta.url));
    const result = spawnSync('/bin/bash', [script], {
      env: { HOME: dir, PATH: dir }, encoding: 'utf8', timeout: 5000,
    });
    failsEarly(result, tool);
  });
}

test('fresh-points script names missing mpmath and stops', () => {
  const result = spawnSync('python3', ['-I', '-c', `
import builtins
import runpy
from unittest.mock import patch
original = builtins.__import__
def without_mpmath(name, *args, **kwargs):
    if name == 'mpmath':
        raise ImportError('missing test dependency')
    return original(name, *args, **kwargs)
with patch('builtins.__import__', side_effect=without_mpmath):
    try:
        runpy.run_path('tools/sverif/fresh_points.py', run_name='__main__')
    except SystemExit as error:
        assert str(error) == 'MISSING TOOL: mpmath', str(error)
    else:
        raise AssertionError('missing dependency must stop the script')
`], { cwd: resolve(gate, '../..'), encoding: 'utf8', timeout: 5000 });
  assert.ifError(result.error);
  assert.equal(result.status, 0, result.stdout + result.stderr);
});

const pinStep = 'step "workflow actions are pinned by full commit hash"';
function checkWorkflow(t, text) {
  const dir = sandbox(t);
  if (text !== undefined) {
    mkdirSync(join(dir, '.github/workflows'), { recursive: true });
    if (text !== null) writeFileSync(join(dir, '.github/workflows/ci.yml'), text);
  }
  const start = source.indexOf(pinStep);
  assert.ok(start >= 0, 'gate must check workflow action pins');
  const end = source.indexOf('\nstep ', start + pinStep.length);
  assert.ok(end > start, 'workflow check must precede the next gate step');
  return spawnSync('/bin/bash', ['-c', `set -euo pipefail\nstep() { :; }\n${source.slice(start, end)}`], {
    cwd: resolve(dir), encoding: 'utf8', timeout: 5000,
  });
}
for (const [name, text, status] of [
  ['no workflow folder', undefined, 0],
  ['no workflow files', null, 0],
  ['workflow without actions', '# no actions\n', 0],
  ['pinned action', `steps:\n  - uses: actions/checkout@${'a'.repeat(40)} # v4\n`, 0],
  ['pinned nested action', `steps:\n  - uses: owner/repo/path@${'b'.repeat(40)} # v1\n`, 0],
  ['unpinned action', 'steps:\n  - uses: actions/checkout@v4\n', 1],
  ['pin without tag', `steps:\n  - uses: actions/checkout@${'a'.repeat(40)}\n`, 1],
  ['short hash', `steps:\n  - uses: actions/checkout@${'a'.repeat(39)} # v4\n`, 1],
]) {
  test(`workflow check: ${name}`, (t) => {
    const result = checkWorkflow(t, text);
    assert.ifError(result.error);
    assert.equal(result.status, status, result.stdout + result.stderr);
  });
}

const releaseStep = 'step "release files: CITATION.cff and .zenodo.json"';
const root = fileURLToPath(new URL('../../', import.meta.url));
function checkRelease(t, mutate = () => {}) {
  const dir = sandbox(t);
  const citation = readFileSync(join(root, 'CITATION.cff'), 'utf8');
  const zenodo = JSON.parse(readFileSync(join(root, '.zenodo.json'), 'utf8'));
  const files = { citation, zenodo };
  mutate(files);
  writeFileSync(join(dir, 'CITATION.cff'), files.citation);
  writeFileSync(join(dir, '.zenodo.json'), JSON.stringify(files.zenodo));
  const start = source.indexOf(releaseStep);
  assert.ok(start >= 0, 'gate must check release metadata');
  const end = source.indexOf('\nstep ', start + releaseStep.length);
  assert.ok(end > start, 'release check must precede the next gate step');
  return spawnSync('/bin/bash', ['-c', `set -euo pipefail\nstep() { :; }\n${source.slice(start, end)}`], {
    cwd: dir, encoding: 'utf8', timeout: 5000,
  });
}
for (const [name, mutate, status] of [
  ['real files', undefined, 0],
  ['filled Zenodo doi', (files) => { files.zenodo.doi = 'assigned'; }, 1],
  ['filled citation doi', (files) => { files.citation += '\ndoi: "assigned"\n'; }, 1],
  ['filled creator orcid', (files) => { files.zenodo.creators[0].orcid = 'assigned'; }, 1],
  ['filled publication date', (files) => { files.zenodo.publication_date = 'assigned'; }, 1],
  ['filled author orcid', (files) => { files.citation += '\norcid: "assigned"\n'; }, 1],
  ['filled release date', (files) => { files.citation += '\ndate-released: "assigned"\n'; }, 1],
  ['different title', (files) => { files.zenodo.title = 'other'; }, 1],
  ['different license', (files) => { files.zenodo.license = 'MIT'; }, 1],
  ['explicit empty citation fields', (files) => {
    files.citation += '\norcid: ""\ndoi: ""\ndate-released: ""\n';
  }, 0],
]) {
  test(`release check: ${name}`, (t) => {
    const result = checkRelease(t, mutate);
    assert.ifError(result.error);
    assert.equal(result.status, status, result.stdout + result.stderr);
    if (status !== 0) assert.match(result.stderr, /release files:/);
  });
}

const packageStep = 'step "crates.io package: file list and size"';
const repositoryList = (() => {
  const listed = spawnSync('cargo', ['package', '--list', '--allow-dirty', '--offline'], {
    cwd: root, encoding: 'utf8', timeout: 30000,
  });
  return listed.status === 0 ? listed.stdout.split('\n').filter(Boolean) : null;
})();
function checkPackage(t, files, exitCode = 0) {
  const dir = sandbox(t);
  const bin = join(dir, 'bin');
  mkdirSync(bin);
  writeFileSync(join(dir, 'list.txt'), files.map((file) => `${file}\n`).join(''));
  writeFileSync(join(bin, 'cargo'), `#!/bin/sh\ncat "${join(dir, 'list.txt')}"\nexit ${exitCode}\n`, { mode: 0o755 });
  const start = source.indexOf(packageStep);
  assert.ok(start >= 0, 'gate must check the crates.io package');
  const end = source.indexOf('\nstep ', start + packageStep.length);
  assert.ok(end > start, 'package check must precede the next gate step');
  return spawnSync('/bin/bash', ['-c', `set -euo pipefail\nstep() { :; }\n${source.slice(start, end)}`], {
    cwd: dir, encoding: 'utf8', timeout: 10000, env: { ...process.env, PATH: `${bin}:${process.env.PATH}` },
  });
}
for (const [name, edit, exitCode, message] of [
  ['list of this repository', (files) => files, 0, null],
  ['extra path tools/gate.sh', (files) => [...files, 'tools/gate.sh'], 0, /not allowed.*tools\/gate\.sh/],
  ['missing LICENSE-MIT', (files) => files.filter((file) => file !== 'LICENSE-MIT'), 0, /missing.*LICENSE-MIT/],
  ['cargo exits 1', (files) => files, 1, /cargo package --list failed/],
]) {
  test(`crates.io package check: ${name}`, (t) => {
    assert.ok(repositoryList, 'cargo package --list must pass on this repository');
    const result = checkPackage(t, edit(repositoryList), exitCode);
    assert.ifError(result.error);
    if (message === null) {
      assert.equal(result.status, 0, result.stdout + result.stderr);
      assert.match(result.stdout, /^crates\.io package: \d+ files, archive \d+ bytes$/m);
    } else {
      assert.equal(result.status, 1, result.stdout + result.stderr);
      assert.match(result.stderr, message);
    }
  });
}

// Each test runs the gate's own PyPI publish step and pin step against a wheels.yml variant.
const pypiStep = 'step "PyPI publish job: py-v* tag trigger, publish needs the build, pypi environment, id-token only in publish"';
function checkPypi(t, text) {
  const dir = sandbox(t);
  mkdirSync(join(dir, '.github/workflows'), { recursive: true });
  writeFileSync(join(dir, '.github/workflows/wheels.yml'), text);
  const start = source.indexOf(pypiStep);
  assert.ok(start >= 0, 'gate must check the PyPI publish job');
  const end = source.indexOf('\nstep ', start + pypiStep.length);
  assert.ok(end > start, 'PyPI check must precede the next gate step');
  return spawnSync('/bin/bash', ['-c', `set -euo pipefail\nstep() { :; }\n${source.slice(start, end)}`], {
    cwd: dir, encoding: 'utf8', timeout: 10000,
  });
}
const wheelsText = readFileSync(join(root, '.github/workflows/wheels.yml'), 'utf8');
const toolchainPin = /dtolnay\/rust-toolchain@[0-9a-f]{40} # stable/;
for (const [name, text, status] of [
  ['real wheels.yml', wheelsText, 0],
  ['publish job removed', wheelsText.replace(/\n  publish:[\s\S]*$/, '\n'), 1],
  ['publish does not need the build', wheelsText.replace('    needs: wheels\n', ''), 1],
  ['no py-v tag trigger', wheelsText.replace('tags: ["py-v*"]', 'tags: ["v*"]'), 1],
  ['id-token in the build job', wheelsText.replace('  wheels:\n    name:', '  wheels:\n    permissions:\n      id-token: write\n    name:'), 1],
]) {
  test(`PyPI publish check: ${name}`, (t) => {
    const result = checkPypi(t, text);
    assert.ifError(result.error);
    assert.equal(result.status, status, result.stdout + result.stderr);
    if (status !== 0) assert.match(result.stderr, /PyPI publish job:/);
  });
}
test('PyPI publish check: unpinned toolchain action fails the pin step', (t) => {
  assert.match(wheelsText, toolchainPin);
  const result = checkWorkflow(t, wheelsText.replace(toolchainPin, 'dtolnay/rust-toolchain@stable # stable'));
  assert.ifError(result.error);
  assert.equal(result.status, 1, result.stdout + result.stderr);
});

test('CI runs setup, prerequisite tests, and the gate in order with pinned actions', (t) => {
  const workflow = readFileSync(join(root, '.github/workflows/ci.yml'), 'utf8');
  const result = checkWorkflow(t, workflow);
  assert.ifError(result.error);
  assert.equal(result.status, 0, result.stdout + result.stderr);
  assert.match(workflow, /^name: gate$/m);
  assert.match(workflow, /^on:\n {2}push:\n {4}branches: \[main, 'dev-\*', 'release\/\*\*'\]\n {4}tags: \['\*\*'\]\n {2}pull_request:\n/m);
  assert.match(workflow, /^permissions:\n  contents: read$/m);
  assert.match(workflow, /^  gate:\n    runs-on: ubuntu-24\.04$/m);
  const commands = [
    'bash .github/workflows/gate-setup.sh',
    'node --test .github/workflows/gate-prerequisites.mjs',
    'nice -n 10 tools/gate.sh',
  ];
  let previous = -1;
  for (const command of commands) {
    const index = workflow.indexOf(`- run: ${command}\n`);
    assert.ok(index > previous, `CI must run ${command} in order`);
    previous = index;
  }
});

const releaseText = readFileSync(join(root, '.github/workflows/release.yml'), 'utf8');
// Trusted publishing contract: no stored token, the crate token comes from the OIDC step output only.
const releaseTokenEnv = '        env:\n          CARGO_REGISTRY_TOKEN: ${{ steps.auth.outputs.token }}\n';
function assertReleaseWorkflow(workflow) {
  assert.match(workflow, /^name: release$/m);
  assert.match(workflow, /^on:\n {2}push:\n {4}tags: \["v\*"\]\n {2}workflow_dispatch:\n/m);
  assert.match(workflow, /^permissions:\n {2}contents: read\n/m);
  assert.doesNotMatch(workflow, /secrets\./);
  const [, check, publish] = workflow.split(/^ {2}(?:check|publish-crate):\n/m);
  assert.ok(check && publish, 'jobs check and publish-crate must exist');
  assert.doesNotMatch(check, /id-token|tools\/gate\.sh/);
  assert.match(check, /test "\$\{GITHUB_REF_NAME\}" = "v\$\{v\}"/);
  assert.match(check, /- run: cargo package --locked/);
  assert.match(publish, /^ {4}needs: check\n/m);
  assert.match(publish, /^ {4}if: startsWith\(github\.ref, 'refs\/tags\/v'\)\n/m);
  assert.match(publish, /^ {4}environment: crates-io$/m);
  assert.match(publish, /^ {6}id-token: write$/m);
  assert.match(publish, /id: exists/);
  assert.equal((workflow.match(/CARGO_REGISTRY_TOKEN/g) ?? []).length, 1);
  assert.ok(publish.includes(`- run: cargo publish --locked\n        if: steps.exists.outputs.found == 'false'\n${releaseTokenEnv}`),
    'crate token must come from steps.auth.outputs.token in the conditional cargo publish step env');
}

test('release workflow: tag trigger, OIDC token only in publish job, pinned actions', (t) => {
  assertReleaseWorkflow(releaseText);
  const result = checkWorkflow(t, releaseText);
  assert.ifError(result.error);
  assert.equal(result.status, 0, result.stdout + result.stderr);
});

for (const [name, mutate, message] of [
  ['stored secret token', (text) => text.replace('${{ steps.auth.outputs.token }}', '${{ secrets.CARGO_REGISTRY_TOKEN }}'),
    /secrets/],
  ['id-token in the check job', (text) => text.replace('  check:\n    runs-on: ubuntu-24.04\n',
    '  check:\n    runs-on: ubuntu-24.04\n    permissions:\n      id-token: write\n'), /doesNotMatch|id-token/],
  ['environment removed', (text) => text.replace('    environment: crates-io\n', ''), /environment: crates-io/],
]) {
  test(`release workflow: mutation ${name} fails`, () => {
    assertReleaseWorkflow(releaseText);
    const workflow = mutate(releaseText);
    assert.notEqual(workflow, releaseText, 'mutation must change the text');
    assert.throws(() => assertReleaseWorkflow(workflow), message);
  });
}

// The tools come from the shared gate image, so the setup script must install none.
const setupText = readFileSync(join(root, '.github/workflows/gate-setup.sh'), 'utf8');
const installers = /\b(?:apt-get|apt|sudo|npm install|npm i |pip3? install|go install|rustup (?:toolchain|target|component) (?:install|add)|cargo install|gem install|cpanm|brew install)\b/;
test('setup script installs no tool', () => {
  for (const line of setupText.split('\n')) {
    assert.doesNotMatch(line, installers, `setup must not install a tool: ${line}`);
  }
});
test('setup script fetches every tracked Cargo.lock with cargo fetch --locked', () => {
  assert.match(setupText, /git ls-files '\*Cargo\.lock'/);
  assert.match(setupText, /cargo fetch --locked --manifest-path "\$folder\/Cargo\.toml"/);
});
test('gate requires maturin', () => {
  assert.match(source, /require_tools[\s\S]*gfortran cobc maturin R Rscript/);
});
test('gate job runs in the shared image by sha256 digest', (t) => {
  const workflow = readFileSync(join(root, '.github/workflows/ci.yml'), 'utf8');
  assert.match(workflow, /^ {4}container:\n {6}image: ghcr\.io\/ricemath\/ricemath-gate@sha256:[0-9a-f]{64}$/m);
  assert.doesNotMatch(workflow, /ghcr\.io\/ricemath\/ricemath-gate:/);
  const result = checkWorkflow(t, workflow);
  assert.ifError(result.error);
  assert.equal(result.status, 0, result.stdout + result.stderr);
});
test('gate checkout has full history', () => {
  const workflow = readFileSync(join(root, '.github/workflows/ci.yml'), 'utf8');
  assert.match(workflow, /uses: actions\/checkout@[0-9a-f]{40} # v[\d.]+\n {8}with:\n {10}fetch-depth: 0\n/);
});
test('gate job marks the workspace as a safe directory', () => {
  const workflow = readFileSync(join(root, '.github/workflows/ci.yml'), 'utf8');
  assert.match(workflow, /^ {6}- run: git config --global --add safe\.directory "\$GITHUB_WORKSPACE"$/m);
});

function assertWheelLicenceWorkflow(text) {
  const steps = text.split(/^      - /m).filter((step) => step.includes('run:'));
  const builds = steps.filter((step) => /maturin build/.test(step));
  assert.ok(builds.length > 0, 'wheel workflow must contain maturin builds');
  for (const step of builds) {
    const buildAt = step.indexOf('maturin build');
    const stageAt = step.indexOf('tools/python/stage_licences.sh');
    assert.ok(stageAt >= 0 && stageAt < buildAt, 'each maturin build must stage licence files first');
  }
  const wheelJobs = text.split(/^  [a-zA-Z0-9_-]+:\n/m).filter((job) => /maturin build/.test(job));
  for (const job of wheelJobs) {
    const uploadAt = job.indexOf('actions/upload-artifact@');
    const checkAt = job.indexOf('tools/python/check_wheel_licences.py');
    assert.ok(checkAt >= 0, 'each wheel job must check its built wheels');
    assert.ok(uploadAt < 0 || checkAt < uploadAt, 'wheel licence check must precede artifact upload');
  }
}

test('wheel licence workflow: builds stage and check licences, changed copy is refused', () => {
  assertWheelLicenceWorkflow(wheelsText);
  const mutations = [
    [wheelsText.replace('bash tools/python/stage_licences.sh\n          cd python', 'cd python'), /stage licence files first/],
    [wheelsText.replace(/^.*tools\/python\/check_wheel_licences\.py.*\n/gm, ''), /each wheel job must check/],
  ];
  for (const [changed, message] of mutations) {
    assert.notEqual(changed, wheelsText, 'mutation must change the workflow text');
    assert.throws(() => assertWheelLicenceWorkflow(changed), message);
  }
});
