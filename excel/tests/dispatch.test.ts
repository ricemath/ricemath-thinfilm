import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { load } from "../../wasm/js/thinfilm.js";
import { engine, setEngine } from "../src/engine.ts";
import {
  brewsterAngle,
  criticalAngle,
  refractionAngle,
  tirPhaseShifts,
} from "../src/functions.ts";

const wasmPath = process.env["RICEMATH_THINFILM_WASM"];

function bits(x: number): bigint {
  return new DataView(new Float64Array([x]).buffer).getBigUint64(0);
}

await test("engine() before setEngine throws", (): void => {
  assert.throws(() => engine(), /setEngine/);
});

assert.ok(wasmPath !== undefined && wasmPath !== "", "RICEMATH_THINFILM_WASM is not set");
const module = await load(await readFile(wasmPath));
setEngine(module);
const f64 = module.f64;

await test("angle functions equal the wrapper bit for bit", (): void => {
  assert.equal(bits(brewsterAngle(1, 1.5)), bits(f64.brewsterAngle(1, 1.5)));
  assert.equal(bits(criticalAngle(1.5, 1)), bits(f64.criticalAngle(1.5, 1)));
  assert.equal(bits(refractionAngle(1, 1.5, 0.5)), bits(f64.refractionAngle(1, 1.5, 0.5)));
});

await test("tirPhaseShifts returns one row in field order", (): void => {
  const expected = f64.tirPhaseShifts(1.5, 1, 1);
  const row = tirPhaseShifts(1.5, 1, 1);
  assert.equal(row.length, 1);
  assert.equal(row[0]?.length, 2);
  assert.equal(bits(row[0]?.[0] ?? Number.NaN), bits(expected[0]));
  assert.equal(bits(row[0]?.[1] ?? Number.NaN), bits(expected[1]));
});

await test("one invalid input throws #NUM! naming the input", (): void => {
  assert.throws(
    () => brewsterAngle(-1, 1.5),
    (error: unknown): boolean =>
      error instanceof Error && error.name === "#NUM!" && error.message.includes("incident"),
  );
});

await test("no value throws #NUM!", (): void => {
  assert.throws(
    () => criticalAngle(1, 1.5),
    (error: unknown): boolean => error instanceof Error && error.name === "#NUM!",
  );
});
