/** Given/When/Then checks for assistant discovery and the installed package resource. */
import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import test from 'node:test';

const root = fileURLToPath(new URL('../', import.meta.url));
const catalogue = JSON.parse(readFileSync(new URL('../docs/assistant/functions.json', import.meta.url)));
const python = process.env.ASSISTANT_PYTHON || 'python3';
const env = { ...process.env, PYTHONDONTWRITEBYTECODE: '1' };
if (process.env.ASSISTANT_PYTHON) delete env.PYTHONPATH;

function run(args) {
  const result = spawnSync(python, args, { cwd: root, env, encoding: 'utf8', timeout: 15000 });
  assert.ifError(result.error);
  assert.equal(result.status, 0, result.stdout + result.stderr);
  return result.stdout;
}

test('Given a missing function, wrong example or unfindable question, the checker names the fault', () => {
  assert.match(run(['tools/check_assistant.py', 'pyrmaththinfilm', '--self-test']), /assistant: good/);
});

test('Given every plain public function, its example runs and each question finds it in the first three', () => {
  assert.match(run(['tools/check_assistant.py', 'pyrmaththinfilm']), /58 functions, 50 questions/);
});

test('Given the installed package, importlib.resources opens the exact documentation catalogue', () => {
  run(['-c', `
import importlib.resources
import os
from pathlib import Path
import pyrmaththinfilm
resource = importlib.resources.files("pyrmaththinfilm").joinpath("assistant.json")
assert resource.read_bytes() == Path("docs/assistant/functions.json").read_bytes()
if os.environ.get("ASSISTANT_PYTHON"):
    assert not Path(pyrmaththinfilm.__file__).resolve().is_relative_to(Path("python").resolve())
`]);
});

test('Given the catalogue, all groups have questions and forms are existing alternative calls', () => {
  const names = catalogue.functions.map(entry => entry.function);
  assert.deepEqual(names, [...new Set(names)].sort());
  const questions = readFileSync(new URL('../docs/assistant/questions.tsv', import.meta.url), 'utf8')
    .trim().split('\n').map(line => line.split('\t'));
  const covered = new Set(questions.map(([, name]) => catalogue.functions.find(e => e.function === name).group));
  assert.deepEqual([...covered].sort(), catalogue.groups.map(g => g.id).sort());
  for (const entry of catalogue.functions) {
    assert.equal(typeof entry.whole_task, 'boolean');
    assert.equal(entry.other_names.some(name => name.startsWith('THINFILM.')), true);
    assert.deepEqual(entry.forms, [entry.function + '_f32']);
    for (const field of [...entry.inputs, ...entry.outputs]) {
      for (const key of ['name', 'unit', 'meaning']) assert.ok(field[key].length > 0);
    }
  }
  run(['-c', `
import json
import pyrmaththinfilm as package
for entry in json.load(open("docs/assistant/functions.json"))["functions"]:
    for form in entry["forms"]:
        assert callable(getattr(package, form)), form
`]);
});
