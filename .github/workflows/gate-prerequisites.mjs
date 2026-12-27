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
  'gofumpt', 'goimports', 'golangci-lint', 'mh_lint', 'mh_metric', 'mh_style',
  'mkoctfile', 'node', 'octave', 'perl', 'perlcritic', 'perltidy', 'prove',
  'python3', 'ruff', 'rustup', 'staticcheck', 'tsc', 'eslint', 'prettier'];
const targets = ['thumbv7em-none-eabihf', 'wasm32-unknown-unknown'];

function sandbox(t) {
  const dir = mkdtempSync(join(tmpdir(), 'thinfilm-gate-'));
  t.after(() => rmSync(dir, { recursive: true, force: true }));
  return dir;
}

function runGate(t, { missing, target, rustupFails, module, component } = {}) {
  const home = sandbox(t);
  const bin = join(home, 'bin');
  mkdirSync(bin);
  symlinkSync('/usr/bin/dirname', join(bin, 'dirname'));
  for (const tool of tools) {
    if (tool === missing) continue;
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
    if (tool === 'perl' || tool === 'python3') body = module ?
      `case "$*" in *'${module}'*) exit 9;; esac\nexit 0` : 'exit 0';
    writeFileSync(join(bin, tool), `#!/bin/bash\n${body}\n`, { mode: 0o755 });
  }
  const jsTools = join(home, 'js-tools');
  for (const name of ['@types/node', 'typescript-eslint']) {
    if (name !== module) mkdirSync(join(jsTools, 'node_modules', name), { recursive: true });
  }
  return spawnSync('/bin/bash', [gate], {
    env: { HOME: home, PATH: bin, RICEMATH_JS_TOOLS: jsTools },
    encoding: 'utf8', timeout: 5000,
  });
}

function failsEarly(result, message) {
  assert.ifError(result.error);
  assert.equal(result.status, 1, result.stdout + result.stderr);
  assert.ok(result.stderr.includes(`gate: ERROR: ${message}`), result.stderr);
  assert.doesNotMatch(result.stdout + result.stderr, /SKIPPED|GATE GREEN|unexpected cargo invocation/);
}

test('all prerequisites present allow the gate to reach cargo checks', (t) => {
  const result = runGate(t);
  assert.ifError(result.error);
  assert.equal(result.status, 73, result.stdout + result.stderr);
  assert.match(result.stderr, /unexpected cargo invocation/);
  assert.doesNotMatch(result.stdout + result.stderr, /gate: ERROR:|SKIPPED|GATE GREEN/);
});

for (const tool of tools) {
  test(`missing tool ${tool} fails before cargo`, (t) => {
    failsEarly(runGate(t, { missing: tool }), `required tool ${tool} is not installed`);
  });
}
for (const target of targets) {
  test(`missing target ${target} fails before cargo`, (t) => {
    failsEarly(runGate(t, { target }),
      `required Rust target ${target} is not installed (rustup target add ${target})`);
  });
}
test('rustup failure is reported before cargo', (t) => {
  failsEarly(runGate(t, { rustupFails: true }), 'cannot list installed Rust targets');
});
for (const module of ['FFI::Platypus', 'Test2::V0', 'pytest', '@types/node', 'typescript-eslint']) {
  test(`missing module ${module} fails before builds`, (t) => {
    const language = module.includes('::') ? 'Perl' : module === 'pytest' ? 'Python' : 'JavaScript';
    failsEarly(runGate(t, { module }), `required ${language} module ${module} is missing`);
  });
}
for (const [component, name] of [['fmt', 'rustfmt'], ['clippy', 'clippy']]) {
  test(`missing Rust component ${name} fails before builds`, (t) => {
    failsEarly(runGate(t, { component }), `required Rust component ${name} is not installed`);
  });
}

test('only repository-file and optional cross-target skip paths remain', () => {
  assert.doesNotMatch(source, /\bhave(?:_go)?\b|CGO_ENABLED=0 go test/);
  const skips = source.split('\n').filter((line) => line.includes('SKIPPED:'));
  assert.ok(skips.length > 0);
  const fileSkip = /SKIPPED: (?:no C files|no JavaScript files|excel\/tools\/addin\.mjs|excel\/manifest\.xml|target\/wasm\/thinfilm\.wasm)/;
  // The Windows cross compiler and its Rust target are outside the prerequisite list.
  // ARM64 NEON checks also depend on an optional Rust target and cross-runner tools.
  // The Python wheel step also skips when setuptools or wheel is not installed.
  // The Ada steps print one SKIPPED line when their tool is missing.
  const crossSkip = /SKIPPED: (?:\$XLL_CC is not installed|Rust target \$XLL_TARGET is not installed|setuptools or wheel is not installed|ARM64 batch tests need qemu-aarch64 and aarch64-linux-gnu-gcc|ARM64 NEON checks need the aarch64-unknown-linux-gnu Rust target|(?:gprbuild|gnatformat|gnatcheck|gnatprove)[^;]* is not installed|gprbuild or AUnit is not installed|gfortran is not installed; Fortran tests|cobc is not installed; COBOL tests)/;
  for (const line of skips) {
    assert.ok(fileSkip.test(line) || crossSkip.test(line), line);
    if (fileSkip.test(line)) assert.doesNotMatch(line, /installed|\bor tsc\b/);
  }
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
  assert.match(source, /command -v maturin/);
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
