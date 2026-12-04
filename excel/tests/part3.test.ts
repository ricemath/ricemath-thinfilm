import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { load } from "../../wasm/js/thinfilm.js";
import type { Complex, Layer } from "../../wasm/js/thinfilm.js";
import { setEngine } from "../src/engine.ts";
import * as functions from "../src/functions.ts";
import { bits } from "./lib/fixtures.ts";

type Argument = number | Complex | Layer | Layer[];
type Value = number | Complex | readonly number[];
type Binding = (...args: (number | number[][])[]) => number | number[][];
const bindings = functions as unknown as Record<string, Binding>;
function input(value: Argument): number | number[][] {
  if (typeof value === "number") return value;
  if (Array.isArray(value))
    return value.map((v): number[] => [v.index.re, v.index.im, v.thickness]);
  if ("index" in value) return [[value.index.re], [value.index.im, value.thickness]];
  return [[value.re], [value.im]];
}
function flat(value: Value): number[] {
  return typeof value === "number" ? [value] : "re" in value ? [value.re, value.im] : [...value];
}
function cases(k: number): [string, Argument[]][] {
  const layer = { index: { re: 1.8, im: 0.02 * k }, thickness: 100 + k * 20 };
  const layers = [layer, { index: { re: 1.4, im: 0.01 }, thickness: 80 }];
  const stack = [k, 1, layers, { re: 1.5, im: 0.03 }, 550 + 50 * k, 0.4] satisfies Argument[];
  const inc = [k, 1, layers, 1.5, 550 + 50 * k, 0.4] satisfies Argument[];
  const rp = { re: 0.2 + k * 0.1, im: -0.1 },
    rs = { re: -0.4, im: 0.05 };
  return [
    ["cascadeTransmittance", [0.8, 0.2, 0.1, 0.9, 1 - 0.2 * k]],
    ["slabReflectance", [k, 1, layer, 1.5, 550, 0.3]],
    ["slabTransmittance", [k, 1, layer, 1.5, 550, 0.3]],
    ["incoherentStackReflectance", inc],
    ["incoherentStackTransmittance", inc],
    ["incoherentStackAbsorptance", inc],
    ["quarterWaveThickness", [1.5, 550 + k * 50, 0.2]],
    ["braggReflectance", [2.1, 1.4, k * 2000, 1, 1.5]],
    ["idealArIndex", [1, 1.5 + k * 0.1]],
    ["quarterWaveArReflectance", [1, 1.3 + k * 0.1, 1.5]],
    ["vCoatThicknesses", [1, 1.1, 1.6, 2.25, 550 + k * 50]],
    ["braggBandwidth", [2 + k, 1.4]],
    ["stackReflection", stack],
    ["stackTransmission", stack],
    ["stackReflectance", stack],
    ["stackTransmittance", stack],
    ["stackAbsorptance", stack],
    ["stackLayerAbsorptance", [...stack, k]],
    ["stackLayerAbsorptances", stack],
    ["stackFluxAt", [...stack, k, k * 40]],
    ["stackAbsorptionDensity", [...stack, k, k * 40]],
    ["ellipsometricAngles", [rp, rs]],
    ["pseudoDielectric", [rp, rs, 1, 0.7]],
    ["stackEllipsometricAngles", stack.slice(1)],
    ["rhoFromAngles", [0.3 + k * 0.1, -0.5]],
    ["ellipsometricNsc", [0.3 + k * 0.1, -0.5]],
    ["pseudoDielectricFromAngles", [0.3 + k * 0.1, -0.5, 1, 0.7]],
  ];
}
await test("all 27 part 3 custom functions exist", (): void => {
  assert.equal(cases(0).length, 27);
  for (const [name] of cases(0)) assert.equal(typeof bindings[name], "function", name);
});
const wasm = process.env.RICEMATH_THINFILM_WASM;
assert.ok(wasm, "RICEMATH_THINFILM_WASM is not set");
const module = await load(readFileSync(wasm));
setEngine(module);
const wrapper = module.f64 as unknown as Record<string, (...args: Argument[]) => Value>;
for (const k of [0, 1]) {
  for (const [name, args] of cases(k)) {
    await test(`${name} input ${String(k)} equals wrapper bits and shape`, (): void => {
      const fn = bindings[name],
        direct = wrapper[name];
      assert.ok(fn, `missing custom function: ${name}`);
      assert.ok(direct, name);
      const expected = flat(direct(...args)),
        actual = fn(...args.map(input));
      assert.equal(bits(typeof actual === "number" ? [actual] : actual.flat()), bits(expected));
      if (typeof actual !== "number") {
        assert.deepEqual(
          actual.map((row): number => row.length),
          name === "stackLayerAbsorptances" ? expected.map((): number => 1) : [expected.length],
        );
      }
    });
  }
}
await test("one invalid input per module maps to #NUM!", (): void => {
  for (const [name, args, field] of [
    ["cascadeTransmittance", [-1, 0, 0, 1, 1], "front_transmittance"],
    ["quarterWaveThickness", [-1, 550, 0], "index"],
    ["stackReflectance", [0, -1, [], [[1.5, 0]], 550, 0], "ambient"],
    ["rhoFromAngles", [-1, 0], "psi"],
  ] satisfies [string, (number | number[][])[], string][]) {
    const fn = bindings[name];
    assert.ok(fn, name);
    assert.throws(
      () => fn(...args),
      (error: unknown): boolean =>
        error instanceof Error && error.name === "#NUM!" && error.message.includes(field),
    );
  }
});

await test("integer bounds, malformed layers, and empty stack output", (): void => {
  const invalid = (error: unknown): boolean => error instanceof Error && error.name === "#NUM!";
  for (const value of [-1, 0.5, Number.NaN, Number.POSITIVE_INFINITY, 4294967296]) {
    assert.throws(() => functions.braggReflectance(2, 1.5, value, 1, 1.5), invalid);
    assert.throws(
      () => functions.stackLayerAbsorptance(0, 1, [[1.5, 0, 100]], [[1.5, 0]], 550, 0, value),
      invalid,
    );
  }
  assert.throws(
    () => functions.stackReflectance(0, 1, [[1.5, 0]], [[1.5, 0]], 550, 0),
    (error: unknown): boolean => error instanceof Error && error.name === "#VALUE!",
  );
  assert.deepEqual(functions.stackLayerAbsorptances(0, 1, [], [[1.5, 0]], 550, 0), []);
});
