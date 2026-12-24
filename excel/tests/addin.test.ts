import assert from "node:assert/strict";
import { cpSync, mkdtempSync, readFileSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { spawnSync } from "node:child_process";
import { test } from "node:test";
const root = new URL("../../", import.meta.url);
function sandbox(): string {
  const dir = mkdtempSync(join(tmpdir(), "thinfilm-addin-"));
  cpSync(new URL("excel", root), join(dir, "excel"), { recursive: true });
  return dir;
}
function run(dir: string, ...args: string[]): string {
  const result = spawnSync(process.execPath, ["excel/tools/addin.mjs", ...args], {
    cwd: dir,
    encoding: "utf8",
  });
  assert.equal(result.status, 0, result.stderr);
  return result.stdout;
}
function rejected(dir: string, command: string, expected: RegExp): void {
  const result = spawnSync(process.execPath, ["excel/tools/addin.mjs", command, "--check"], {
    cwd: dir,
    encoding: "utf8",
  });
  assert.notEqual(result.status, 0);
  assert.match(result.stderr, expected);
}
await test("Given JSDoc, when generated and checked, then all 96 ids match registration", (): void => {
  const dir = sandbox();
  run(dir, "functions-json");
  run(dir, "functions-json", "--check");
  const metadata = JSON.parse(
    readFileSync(join(dir, "excel/generated/functions.json"), "utf8"),
  ) as {
    functions: { id: string; parameters: { dimensionality: string }[]; result: { type: string } }[];
  };
  assert.equal(metadata.functions.length, 96);
  const register =
    readFileSync(join(dir, "excel/src/register.ts"), "utf8") +
    readFileSync(join(dir, "excel/src/uncertain_ids.ts"), "utf8");
  const ids = [...register.matchAll(/^  ([A-Z_0-9]+): (?:functions|uncertain)\./gm)].map(
    (m) => m[1],
  );
  assert.deepEqual(ids.sort(), metadata.functions.map((f) => f.id).sort());
  assert.ok(metadata.functions.every((f) => f.result.type === "number"));
  assert.deepEqual(
    metadata.functions
      .find((f) => f.id === "STACK_LAYER_ABSORPTANCE")
      ?.parameters.map((p) => p.dimensionality),
    ["scalar", "scalar", "matrix", "matrix", "scalar", "scalar", "scalar"],
  );
});
await test("Given changed or missing param text, when checked, then the function is named", (): void => {
  for (const text of ["Changed description.", ""]) {
    const dir = sandbox(),
      file = join(dir, "excel/src/functions.ts");
    writeFileSync(
      file,
      readFileSync(file, "utf8").replace(/@param incident [^\n]+/, `@param incident ${text}`),
    );
    rejected(dir, "functions-json", /BREWSTER_ANGLE/);
  }
  const dir = sandbox(),
    file = join(dir, "excel/src/functions.ts");
  writeFileSync(file, readFileSync(file, "utf8").replace("Brewster angle of one interface.", ""));
  rejected(dir, "functions-json", /BREWSTER_ANGLE/);
});
await test("Given invalid manifest resources, namespace or XML, when checked, then rejected", (): void => {
  const dir = sandbox(),
    file = join(dir, "excel/manifest.xml");
  run(dir, "check-manifest");
  const original = readFileSync(file, "utf8");
  for (const [before, after, message] of [
    ["THINFILM", "WRONG", /namespace/i],
    ["excel/src/functions.html", "missing.html", /missing/i],
    ["</Hosts>", "</Wrong>", /XML/i],
    ["0.1.2.0", "0.2.0.0", /Version/],
  ] as const) {
    writeFileSync(file, original.replaceAll(before, after));
    rejected(dir, "check-manifest", message);
  }
});
