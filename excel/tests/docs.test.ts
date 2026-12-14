import assert from "node:assert/strict";
import { execFile } from "node:child_process";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { promisify } from "node:util";

const root = new URL("../../", import.meta.url);
const execute = promisify(execFile);
const marker = "<!-- expected output of excel/examples/example.ts -->";

function document(): string {
  return readFileSync(new URL("docs/excel.md", root), "utf8");
}

function block(doc: string, language: string): { text: string; line: number } {
  const start = doc.indexOf(marker);
  assert.ok(start >= 0, "missing example marker");
  const fence = "```" + language + "\n";
  const at = doc.indexOf(fence, start);
  assert.ok(at >= 0, `missing ${language} block after example marker`);
  const body = at + fence.length;
  const end = doc.indexOf("```", body);
  assert.ok(end >= 0, `unclosed ${language} block`);
  return { text: doc.slice(body, end), line: doc.slice(0, body).split("\n").length };
}

function compareOutput(doc: string, actual: string): void {
  const expected = block(doc, "text");
  const lines = expected.text.split("\n");
  const output = actual.split("\n");
  for (let i = 0; i < Math.max(lines.length, output.length); i++) {
    assert.equal(output[i], lines[i], `docs/excel.md line ${String(expected.line + i)}`);
  }
}

await test("Given the document, when the example runs, then its output matches", async (): Promise<void> => {
  const doc = document();
  const wasm = process.env.RICEMATH_THINFILM_WASM;
  assert.ok(wasm, "RICEMATH_THINFILM_WASM is not set");
  const result = await execute(
    process.execPath,
    ["--experimental-strip-types", "excel/examples/example.ts", wasm],
    { cwd: root, timeout: 10000 },
  );
  compareOutput(doc, result.stdout);
});

await test("Given one changed output line, when compared, then its document line is named", (): void => {
  const doc = document();
  const expected = block(doc, "text");
  const lines = expected.text.split("\n");
  for (let i = 0; i < lines.length - 1; i++) {
    const changed = [...lines];
    changed[i] = "changed output";
    const altered = doc.replace(expected.text, changed.join("\n"));
    assert.throws(
      (): void => {
        compareOutput(altered, expected.text);
      },
      {
        message: new RegExp(`docs/excel\\.md line ${String(expected.line + i)}\\b`),
      },
    );
  }
});

await test("Given the source, when embedded in the document, then every byte matches", (): void => {
  assert.equal(
    block(document(), "ts").text,
    readFileSync(new URL("excel/examples/example.ts", root), "utf8"),
  );
});

await test("Given metadata, when reading the function table, then every id is documented", (): void => {
  const doc = document();
  const metadata = JSON.parse(
    readFileSync(new URL("excel/generated/functions.json", root), "utf8"),
  ) as { functions: { id: string }[] };
  for (const { id } of metadata.functions) {
    assert.ok(doc.includes(`| \`THINFILM.${id}\` |`), `missing function: ${id}`);
  }
});

await test("Given the document, when read, then all required sections and owner steps exist", (): void => {
  const doc = document();
  for (const heading of [
    "Status",
    "Functions",
    "Errors",
    "How it works",
    "Build and sideload",
    "Lint and tests",
    "Example",
  ]) {
    assert.ok(
      doc.includes(`## ${heading}\n`) || doc.includes(`### ${heading}\n`),
      `missing section: ${heading}`,
    );
  }
  assert.match(doc, /Owner steps/);
  assert.match(doc, /Nothing is published/);
  assert.match(doc, /XLL chain follows/);
  assert.match(doc, /double precision \(`f64`\) only/);
  assert.match(doc, /namespace `THINFILM`/);
  assert.match(doc, /node excel\/tools\/addin\.mjs build target\/excel\/dist/);
  assert.match(doc, /HTTPS on `localhost:3000`/);
  assert.match(doc, /URLs are placeholders/);
  assert.match(doc, /Insert > Add-ins > Upload My Add-in/);
  assert.match(doc, /office-addin-manifest validate/);
  assert.ok(
    doc.includes(
      "npm install --prefix ~/.local/share/ricemath-js-tools typescript eslint typescript-eslint prettier @types/node",
    ),
    "missing host tool installation command",
  );
  assert.ok(doc.includes(["// eslint", "disable-next-line <rule> -- <reason>"].join("-")));
  assert.doesNotMatch(doc, /TODO/);
});
