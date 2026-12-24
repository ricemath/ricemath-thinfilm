import { ThinfilmError } from "../../wasm/js/thinfilm.js";
import type { Measured } from "../../wasm/js/thinfilm.js";
import { call, engine, notAvailable } from "./engine.ts";

/** Cells of a range, row by row. */
export type Range = number[][];

interface Outcome {
  readonly value: unknown;
  readonly stdDev: unknown;
  readonly warnings: readonly { readonly output: string; readonly message: string }[];
  readonly unavailable: Readonly<Record<string, string>>;
}
type Method = (...args: unknown[]) => Outcome;

const WIDTH: Readonly<Record<string, number>> = { s: 1, c: 2, l: 3 };

function cells(arg: number | Range, count: number): unknown[] {
  const values: unknown[] = Array.isArray(arg) ? arg.flat() : [arg];
  if (values.length !== count)
    throw new ThinfilmError(100, "bad_call", "", `expected ${String(count)} values`);
  return values;
}
// An empty standard deviation cell counts as 0.
function deviation(cell: unknown): number {
  return cell === "" || cell === null || cell === undefined ? 0 : (cell as number);
}
function measured(values: unknown[], devs: unknown[], at: number): Measured {
  return { value: values[at] as number, stdDev: deviation(devs[at]) };
}
function pair(values: unknown[], devs: unknown[], at: number): object {
  return { re: measured(values, devs, at), im: measured(values, devs, at + 1) };
}

function parts(x: unknown): (number | null)[] {
  if (x === null || typeof x === "number") return [x];
  if (Array.isArray(x)) return x as (number | null)[];
  const complex = x as { re: number | null; im: number | null };
  return [complex.re, complex.im];
}
function names(value: unknown): string[] {
  if (Array.isArray(value)) return value.map((_, i) => String(i));
  return typeof value === "object" && value !== null ? ["re", "im"] : ["value"];
}

/** Rows value, std_dev, note for each output of an uncertain result. */
function table(result: Outcome): Range {
  const values = parts(result.value);
  const devs = parts(result.stdDev);
  const labels = names(result.value);
  const rows = values.map((value, i) => {
    const label = labels[i] ?? "value";
    if (value === null) {
      const why = result.unavailable[label] ?? "unavailable";
      return [notAvailable(why), notAvailable(why), why];
    }
    const note = result.warnings
      .filter((w) => w.output === label)
      .map((w) => w.message)
      .join("; ");
    return [value, devs[i] ?? 0, note];
  });
  // Cells with errors and text are not numbers; Excel accepts them in a returned matrix.
  return rows as unknown as Range;
}

/**
 * Runs the uncertain call of the wasm wrapper for one function. `spec` has one letter for each plain
 * argument: s scalar, c complex, l layer; p, n and o are exact (polarization, pair count, order).
 */
export function uncertain(
  method: string,
  spec: string,
  args: (number | Range)[],
  devs: (number | Range)[],
): Range {
  return call(() => {
    const wire: unknown[] = [];
    let next = 0;
    for (const [i, kind] of Array.from(spec).entries()) {
      const arg = args[i] ?? Number.NaN;
      const count = WIDTH[kind];
      if (count === undefined) {
        wire.push(arg);
        continue;
      }
      const dev = devs[next++] ?? Number.NaN;
      const values = cells(arg, count);
      const stds = cells(dev, count);
      if (kind === "s") wire.push(measured(values, stds, 0));
      else if (kind === "c") wire.push(pair(values, stds, 0));
      else wire.push({ index: pair(values, stds, 0), thickness: measured(values, stds, 2) });
    }
    const functions = engine().f64 as unknown as Record<string, Method>;
    const run = functions[method];
    if (run === undefined)
      throw new ThinfilmError(100, "bad_call", "", `no uncertain call ${method}`);
    return table(run.apply(functions, wire));
  });
}
