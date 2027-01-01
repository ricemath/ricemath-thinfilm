import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { load } from "../../wasm/js/thinfilm.js";
import { setEngine } from "../src/engine.ts";
import * as functions from "../src/functions.ts";
import { bits, decode, fixture, results } from "./lib/fixtures.ts";
// Each letter consumes a scalar, complex range, layer range, triple range, or counted slice.
const layouts: Record<string, string> = Object.fromEntries(
  `normalIndex:cn fresnelReflection:nccn fresnelTransmission:nccn interfaceReflectance:nccn interfaceTransmittance:nccn brewsterAngle:nn criticalAngle:nn refractionAngle:nnn filmReflection:nnlcnn filmTransmission:nnlcnn filmReflectance:nnlcnn filmTransmittance:nnlcnn internalTransmittance:lnn cascadeReflectance:nnnnnn chromaticity:v cielab:vv tristimulus:sssz tirPhaseShifts:nnn tirPhaseDifference:nnn penetrationDepth:nnnn xyzFromCielab:vv cielch:v deltaE76:vv deltaE2000:vv filmPhaseThickness:nlnn filmExtremumWavelength:nnnnn filmThicknessFromFringes:nnnnn roughReflection:nccnnn debyeWallerReflection:nccnnn roughTransmission:nccnnn roughInterfaceReflectance:nccnnn cascadeTransmittance:nnnnn slabReflectance:nnlnnn slabTransmittance:nnlnnn incoherentStackReflectance:nnLnnn incoherentStackTransmittance:nnLnnn incoherentStackAbsorptance:nnLnnn quarterWaveThickness:nnn braggReflectance:nnnnn idealArIndex:nn quarterWaveArReflectance:nnn vCoatThicknesses:nnnnn braggBandwidth:nn stackReflection:nnLcnn stackTransmission:nnLcnn stackReflectance:nnLcnn stackTransmittance:nnLcnn stackAbsorptance:nnLcnn stackLayerAbsorptance:nnLcnnn stackLayerAbsorptances:nnLcnn stackFluxAt:nnLcnnnn stackAbsorptionDensity:nnLcnnnn ellipsometricAngles:cc pseudoDielectric:ccnn stackEllipsometricAngles:nLcnn rhoFromAngles:nn ellipsometricNsc:nn pseudoDielectricFromAngles:nnnn`
    .split(" ")
    .map((entry): [string, string] => entry.split(":") as [string, string]),
);
type Binding = (...args: (number | number[][])[]) => number | number[][];
const bindings = functions as unknown as Record<string, Binding>;
function argumentsFor(layout: string, values: number[]): (number | number[][])[] {
  let at = 0;
  return Array.from(layout).map((shape): number | number[][] => {
    if (shape === "n") return values[at++] ?? Number.NaN;
    const count =
      shape === "c"
        ? 2
        : shape === "l" || shape === "v"
          ? 3
          : shape === "s" || shape === "L"
            ? (values[at++] ?? 0) * (shape === "L" ? 3 : 1)
            : values.length - at;
    const range = values.slice(at, at + count);
    at += count;
    // Multiple rows exercise Excel's row-major flattening for spectra and weights.
    return shape === "s" || shape === "z" ? range.map((v): number[] => [v]) : [range];
  });
}
const declarations = readFileSync(new URL("../../wasm/js/thinfilm.d.ts", import.meta.url), "utf8");
// A member with an uncertain overload appears twice in the declarations; count it once.
const members = Array.from(
  new Set(Array.from(declarations.matchAll(/^  (\w+)\(/gm), (match): string => match[1] ?? "")),
).filter((name): boolean => name !== "call" && name !== "constructor");
const sourceText = readFileSync(new URL("../src/functions.ts", import.meta.url), "utf8");
function coverage(names: string[], available: Record<string, Binding>): void {
  for (const name of names) {
    assert.equal(typeof available[name], "function", `missing custom function: ${name}`);
    assert.ok(layouts[name], `missing replay layout: ${name}`);
    const id = name.replace(/([A-Z])/g, "_$1").toUpperCase();
    assert.equal(
      Array.from(sourceText.matchAll(new RegExp(`@customfunction ${id}\\b`, "g"))).length,
      1,
      name,
    );
  }
}
await test("every wrapper member has exactly one custom function and replay layout", (): void => {
  coverage(members, bindings);
  assert.equal(Object.keys(bindings).length, members.length);
  assert.equal(Object.keys(layouts).length, members.length);
});
await test("missing wrapper binding fails and names the member", (): void => {
  const { stackReflectance: omitted, ...missing } = bindings;
  assert.ok(omitted);
  assert.throws((): void => {
    coverage(members, missing);
  }, /missing custom function: stackReflectance/);
});
await test("every bound f64 fixture replays with equal bits or an Excel error", async (): Promise<void> => {
  const path = process.env.RICEMATH_THINFILM_RESULTS;
  assert.ok(path, "RICEMATH_THINFILM_RESULTS is not set");
  const rows = results(path);
  const wasm = process.env.RICEMATH_THINFILM_WASM;
  assert.ok(wasm, "RICEMATH_THINFILM_WASM is not set");
  const module = await load(readFileSync(wasm));
  setEngine(module);
  const fixtures = new Map<string, Record<string, string>[]>();
  const seen = new Set<string>();
  coverage(
    // The F32 and Ratio forms exist only in the JavaScript package: a cell holds a double, so a
    // sheet has no bigint input and no single-precision result; the f64 function is its form.
    Object.keys(module.f64).filter(
      (name): boolean => name !== "call" && !/(F32|Ratio)$/.test(name),
    ),
    bindings,
  );
  let replayed = 0;
  for (const row of rows) {
    const [, , id, label, args, expected, status, field] = row;
    assert.ok(id && label && args && expected && status && field);
    const [file, line] = label.split(":");
    assert.ok(file && line);
    if (!fixtures.has(file)) {
      fixtures.set(file, fixture(file));
      fixture(`${file}_f32`);
    }
    const source = fixtures.get(file)?.[Number(line) - 1];
    assert.ok(source);
    const name = module.functionNames[Number(id)];
    assert.ok(name);
    assert.equal(name, source.function);
    const member = name.replace(/_([a-z0-9])/g, (_, letter: string): string =>
      letter.toUpperCase(),
    );
    const layout = layouts[member];
    assert.ok(layout, `missing replay layout: ${member}`);
    const fn = bindings[member];
    assert.ok(fn, member);
    const invoke = (): number | number[][] => fn(...argumentsFor(layout, decode(args)));
    if (status === "0") {
      assert.equal(source.error, "-");
      const value = invoke();
      assert.equal(bits(typeof value === "number" ? [value] : value.flat()), expected, label);
      if (typeof value !== "number")
        assert.equal(
          value.length,
          member === "stackLayerAbsorptances" ? value.flat().length : 1,
          label,
        );
    } else {
      const kind = Number(status) & 255;
      assert.throws(
        invoke,
        (error: unknown): boolean =>
          error instanceof Error &&
          error.name === (kind === 1 || kind === 2 ? "#NUM!" : "#VALUE!") &&
          (field === "-" || error.message.includes(field)),
        label,
      );
    }
    seen.add(member);
    replayed++;
  }
  for (const member of members) assert.ok(seen.has(member), `no replay rows: ${member}`);
  assert.equal(replayed, rows.length);
  assert.equal(fixtures.size, 10);
  console.log(`Excel replay: ${String(replayed)} bound f64 rows with equal bits; 0 unbound rows`);
});

await test("range shapes and polarization reject malformed inputs", (): void => {
  const invalid = (error: unknown): boolean => error instanceof Error && error.name === "#VALUE!";
  for (const value of [-1, 0.5, 2, Number.NaN, Number.POSITIVE_INFINITY]) {
    assert.throws(() => functions.fresnelReflection(value, [[1, 0]], [[1, 0]], 0), invalid);
  }
  assert.throws(() => functions.normalIndex([[1]], 0), invalid);
  assert.throws(() => functions.chromaticity([[1, 2]]), invalid);
  assert.throws(() => functions.internalTransmittance([[1, 0]], 0, 1), invalid);
  assert.throws(
    () => functions.filmExtremumWavelength(1, 1, 1, 0, 0.5),
    (error: unknown): boolean =>
      error instanceof Error && error.name === "#NUM!" && error.message.includes("order"),
  );
  assert.deepEqual(decode("-"), []);
  assert.equal(bits(decode(bits([-0, Number.MIN_VALUE]))), bits([-0, Number.MIN_VALUE]));
});
