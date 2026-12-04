import { readFile } from "node:fs/promises";
import { load } from "../../wasm/js/thinfilm.js";
import { setEngine } from "../src/engine.ts";
import {
  brewsterAngle,
  chromaticity,
  filmReflectance,
  interfaceReflectance,
  quarterWaveThickness,
} from "../src/functions.ts";

const path = process.argv[2];
if (!path)
  throw new Error("Usage: node --experimental-strip-types excel/examples/example.ts <wasm>");
setEngine(await load(await readFile(path)));

function cell(formula: string, calculate: () => number | number[][]): void {
  try {
    const result = calculate();
    const values = typeof result === "number" ? [result] : result.flat();
    console.log(`${formula} | ${values.map((value): string => value.toPrecision(12)).join(", ")}`);
  } catch (error: unknown) {
    if (!(error instanceof Error) || !["#NUM!", "#VALUE!"].includes(error.name)) throw error;
    console.log(`${formula} | ${error.name} | ${error.message}`);
  }
}

console.log(
  "Formula | Result (12 significant digits; arrays spill across columns) | Hover message",
);
cell("=THINFILM.BREWSTER_ANGLE(1,1.5)", (): number => brewsterAngle(1, 1.5));
cell("=THINFILM.INTERFACE_REFLECTANCE(0,{1,0},{1.5,0},0)", (): number =>
  interfaceReflectance(0, [[1, 0]], [[1.5, 0]], 0),
);
cell("=THINFILM.FILM_REFLECTANCE(0,1,{1.38,0,100},{1.5,0},550,0)", (): number =>
  filmReflectance(0, 1, [[1.38, 0, 100]], [[1.5, 0]], 550, 0),
);
cell("=THINFILM.QUARTER_WAVE_THICKNESS(1.38,550,0)", (): number =>
  quarterWaveThickness(1.38, 550, 0),
);
cell("=THINFILM.CHROMATICITY({20,30,50})", (): number[][] => chromaticity([[20, 30, 50]]));
cell("=THINFILM.BREWSTER_ANGLE(-1,1.5)", (): number => brewsterAngle(-1, 1.5));
cell("=THINFILM.CHROMATICITY({20,30})", (): number[][] => chromaticity([[20, 30]]));
