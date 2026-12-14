import * as functions from "../../src/functions.ts";

type Argument = number | number[][];

function splitTop(text: string): string[] {
  const parts: string[] = [];
  let depth = 0;
  let start = 0;
  for (let i = 0; i < text.length; i++) {
    const c = text.charAt(i);
    if (c === "{") depth++;
    else if (c === "}") depth--;
    else if (c === "," && depth === 0) {
      parts.push(text.slice(start, i));
      start = i + 1;
    }
  }
  parts.push(text.slice(start));
  return parts;
}

function parseArgument(text: string): Argument {
  const t = text.trim();
  if (!t.startsWith("{")) return Number(t);
  return t
    .slice(1, -1)
    .split(";")
    .map((row): number[] => row.split(",").map(Number));
}

function camel(id: string): string {
  const parts = id.toLowerCase().split("_");
  return parts
    .map((p, i): string => (i === 0 ? p : p.charAt(0).toUpperCase() + p.slice(1)))
    .join("");
}

/** Run one page formula through the add-in code and return the text that the page shows. */
export function replay(formula: string): string {
  const m = /^=THINFILM\.([A-Z0-9_]+)\((.*)\)$/.exec(formula);
  if (!m) throw new Error(`not a formula: ${formula}`);
  const table = functions as unknown as Record<string, (...a: Argument[]) => Argument>;
  const fn = table[camel(m[1] ?? "")];
  if (!fn) throw new Error(`unknown function in ${formula}`);
  try {
    const result = fn(...splitTop(m[2] ?? "").map(parseArgument));
    const values = typeof result === "number" ? [result] : result.flat();
    return `${formula} | ${values.map((v): string => v.toPrecision(12)).join(", ")}`;
  } catch (error: unknown) {
    if (!(error instanceof Error) || !["#NUM!", "#VALUE!"].includes(error.name)) throw error;
    return `${formula} | ${error.name} | ${error.message}`;
  }
}
