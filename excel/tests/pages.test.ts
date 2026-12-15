import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { load } from "../../wasm/js/thinfilm.js";
import { setEngine } from "../src/engine.ts";
import { replay } from "./lib/formula.ts";

const root = new URL("../../", import.meta.url);
const wasm = process.env.RICEMATH_THINFILM_WASM ?? "target/wasm/thinfilm.wasm";
assert.ok(wasm, "RICEMATH_THINFILM_WASM is not set");
setEngine(await load(readFileSync(wasm)));

function examples(doc: string): { line: number; text: string }[] {
  const out: { line: number; text: string }[] = [];
  let fenced = false;
  doc.split("\n").forEach((raw, i): void => {
    const text = raw.trim();
    if (text.startsWith("```")) fenced = !fenced;
    else if (fenced && /^=THINFILM\.[A-Z0-9_]+\(.*\) \| /.test(text))
      out.push({ line: i + 1, text });
  });
  return out;
}

await test("Given the page, when each example formula is replayed, then its output matches the page", (): void => {
  const doc = readFileSync(new URL("docs/excel.md", root), "utf8");
  const found = examples(doc);
  assert.ok(found.length >= 30, "too few examples on the page");
  for (const { line, text } of found) {
    const formula = text.slice(0, text.indexOf(") | ") + 1);
    assert.equal(replay(formula), text, `docs/excel.md line ${String(line)}`);
  }
});

await test("Given the page, when each add-in function is searched, then it has its own section", (): void => {
  const doc = readFileSync(new URL("docs/excel.md", root), "utf8");
  const metadata = JSON.parse(
    readFileSync(new URL("excel/generated/functions.json", root), "utf8"),
  ) as { functions: { id: string }[] };
  const sectioned = metadata.functions.filter(({ id }): boolean =>
    doc.includes(`\n### \`THINFILM.${id}\`\n`),
  );
  assert.ok(sectioned.length >= 30, "too few function sections");
  for (const { id } of metadata.functions) {
    assert.ok(doc.includes(`\`THINFILM.${id}\``), `missing function: ${id}`);
  }
});
