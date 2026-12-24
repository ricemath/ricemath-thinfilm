import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test, type TestContext } from "node:test";
import { load } from "../../wasm/js/thinfilm.js";
import { setEngine } from "../src/engine.ts";
import * as plain from "../src/functions.ts";
import * as uncertain from "../src/uncertain.ts";

const wasmPath = process.env.RICEMATH_THINFILM_WASM;
const root = new URL("../../", import.meta.url);
const WIDTH: Record<string, number> = { s: 1, c: 2, l: 3 };
type Cells = number[][];
type Fn = (...args: (number | Cells)[]) => Cells;

// The wasm wrapper has no polarization letter: the reference column S or P is the lead value.
function leadValue(kind: string, polarization: string): number {
  return kind === "p" ? (polarization === "S" ? 0 : 1) : 4;
}

function buildArgs(
  spec: string,
  pol: string,
  v: number[],
  u: number[],
): { args: (number | Cells)[]; stds: (number | Cells)[] } {
  const args: (number | Cells)[] = [];
  const stds: (number | Cells)[] = [];
  let at = 0;
  for (const kind of spec) {
    const width = WIDTH[kind];
    if (width === undefined) {
      args.push(leadValue(kind, pol));
      continue;
    }
    const scalar = width === 1 && kind === "s";
    args.push(scalar ? (v[at] ?? 0) : [v.slice(at, at + width)]);
    stds.push(scalar ? (u[at] ?? 0) : [u.slice(at, at + width)]);
    at += width;
  }
  return { args, stds };
}

await test("Given the reference table, when the _U functions run, then std_dev agrees", async (context: TestContext): Promise<void> => {
  assert.ok(wasmPath !== undefined && wasmPath !== "", "RICEMATH_THINFILM_WASM is not set");
  setEngine(await load(await readFile(wasmPath)));
  const source = await readFile(new URL("excel/src/uncertain.ts", root), "utf8");
  const specs = new Map(
    [...source.matchAll(/uncertain\(\s*"(\w+)",\s*"(\w+)"/g)].map((m) => [m[1] ?? "", m[2] ?? ""]),
  );
  const table = await readFile(new URL("tests/data/uncertain_reference.tsv", root), "utf8");
  const exported = uncertain as unknown as Record<string, Fn>;
  let checked = 0;
  for (const line of table.split("\n")) {
    if (line === "" || line.startsWith("#")) continue;
    const [name = "", component = "0", pol = "S", values = "", devs = "", rho = "", , sd = ""] =
      line.split("\t");
    if (Number(rho) !== 0) continue; // the add-in treats inputs as independent
    const camel = name.replace(/_(\w)/g, (_, c: string) => c.toUpperCase());
    const spec = specs.get(camel) ?? "";
    const v = values.split(";").map(Number);
    const u = devs.split(";").map(Number);
    const { args, stds } = buildArgs(spec, pol, v, u);
    const fn = exported[`${camel}U`];
    assert.ok(fn !== undefined, `${name}: missing ${camel}U`);
    const rows = fn(...args, ...stds);
    const row = rows[Number(component)];
    assert.ok(row !== undefined, `${name}: no row ${component}`);
    const want = Number(sd);
    assert.ok(
      Math.abs((row[1] ?? Number.NaN) - want) <= 1e-9 * Math.max(Math.abs(want), 1e-20),
      `${name} ${component}: std_dev ${String(row[1])} != ${sd}`,
    );
    assert.equal(typeof row[2], "string", `${name}: note is text`);
    checked++;
  }
  context.diagnostic(`${String(checked)} reference rows`);
  assert.ok(checked >= 50);
});

await test("Given edge cases, when a _U function runs, then it follows the rules", async (): Promise<void> => {
  assert.ok(wasmPath !== undefined && wasmPath !== "", "RICEMATH_THINFILM_WASM is not set");
  setEngine(await load(await readFile(wasmPath)));
  const exact = uncertain.brewsterAngleU(1, 1.5, 0, 0);
  assert.equal(exact.length, 1);
  const [exactRow = []] = exact;
  assert.equal(exactRow[0], plain.brewsterAngle(1, 1.5));
  assert.equal(exactRow[1], 0);
  assert.equal(exactRow[2], "");
  const blank = uncertain.brewsterAngleU(1, 1.5, "" as unknown as number, "" as unknown as number);
  assert.equal(blank[0]?.[1], 0);
  assert.throws(() => uncertain.brewsterAngleU(1, 1.5, -0.1, 0), /incident/);
  assert.throws(() => uncertain.brewsterAngleU(1, 1.5, Number.NaN, 0), /incident/);
  const near = uncertain.brewsterAngleU(0.001, 1.5, 0.001, 0);
  assert.match(String(near[0]?.[2]), /incident/);
  assert.equal(typeof near[0]?.[0], "number");
  assert.throws(() => uncertain.brewsterAngleU(0, 1.5, 0, 0), /incident/);
});
