import assert from "node:assert/strict";
import { readFileSync } from "node:fs";

export function decode(text: string): number[] {
  if (text === "-") return [];
  const view = new DataView(new ArrayBuffer(8));
  return text.split(";").map((hex): number => {
    assert.match(hex, /^[0-9a-f]{16}$/);
    view.setBigUint64(0, BigInt(`0x${hex}`));
    return view.getFloat64(0);
  });
}

export function bits(values: number[]): string {
  const view = new DataView(new ArrayBuffer(8));
  return (
    values
      .map((value): string => {
        view.setFloat64(0, value);
        return view.getBigUint64(0).toString(16).padStart(16, "0");
      })
      .join(";") || "-"
  );
}

export function fixture(name: string): Record<string, string>[] {
  const lines = readFileSync(new URL(`../../../tests/${name}.tsv`, import.meta.url), "utf8")
    .split("\n")
    .filter((line): boolean => line !== "" && !line.startsWith("#"));
  const header = lines.shift()?.split("\t");
  assert.ok(header);
  return lines.map((line): Record<string, string> => {
    const fields = line.split("\t");
    assert.equal(fields.length, header.length);
    return Object.fromEntries(header.map((key, i): [string, string] => [key, fields[i] ?? ""]));
  });
}

export function results(path: string): string[][] {
  const lines = readFileSync(path, "utf8").trimEnd().split("\n");
  const end = lines.pop();
  assert.equal(end, `END ${String(lines.length)}`);
  return lines
    .map((line): string[] => {
      const fields = line.split("\t");
      assert.equal(fields.length, 8);
      assert.equal(fields[0], "R");
      decode(fields[5] ?? "");
      return fields;
    })
    .filter((fields): boolean => fields[1] === "f64");
}
