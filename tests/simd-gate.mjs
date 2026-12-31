// Given missing ARM64 tools, the gate step fails and names the prerequisite.
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { spawnSync } from 'node:child_process';
import test from 'node:test';

const gate = readFileSync(new URL('../tools/gate.sh', import.meta.url), 'utf8');
const block = gate.split('step "ARM64 NEON clippy and batch tests"\n')[1]
  ?.split('node --test tests/simd-gate.mjs')[0];

for (const missing of ['', 'target', 'qemu-aarch64', 'aarch64-linux-gnu-gcc']) {
  test(`ARM64 gate with missing ${missing || 'nothing'}`, () => {
    assert.ok(block, 'ARM64 gate block must exist');
    const script = `
set -euo pipefail
J='-j 2'
require_tool() { command -v \"$1\" >/dev/null || { printf 'MISSING TOOL: %s\\n' \"$1\" >&2; exit 1; }; }
rustup() { ${missing === 'target' ? ':' : 'echo aarch64-unknown-linux-gnu'}; }
command() {
  if [ "\$2" = '${missing}' ]; then return 1; fi
  return 0
}
cargo() { echo "cargo \$*"; }
${block}
echo 'GATE GREEN'
`;
    const result = spawnSync('bash', ['-c', script], { encoding: 'utf8', timeout: 5000 });
    assert.ifError(result.error);
    assert.equal(result.status, missing ? 1 : 0, result.stderr);
    if (missing) assert.match(result.stderr, new RegExp(`MISSING TOOL: ${missing === 'target' ? 'aarch64-unknown-linux-gnu' : missing}`));
    assert.equal(result.stdout.includes('GATE GREEN'), !missing);
    assert.equal((result.stdout.match(/^SKIPPED:/gm) || []).length, 0);
    assert.equal(result.stdout.includes('cargo clippy'), missing !== 'target');
    assert.equal(result.stdout.includes('cargo test'), missing === '');
    if (!missing) assert.match(result.stdout, /--features simd --test batch/);
  });
}
