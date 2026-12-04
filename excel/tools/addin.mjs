import {
  copyFileSync,
  existsSync,
  mkdirSync,
  readFileSync,
  readdirSync,
  writeFileSync,
} from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { execFileSync } from "node:child_process";

const root = resolve(dirname(fileURLToPath(import.meta.url)), "../..");
const read = (file) => readFileSync(join(root, file), "utf8");
const fail = (message) => {
  throw new Error(message);
};
function shape(type) {
  if (!["number", "Range", "number[][]"].includes(type)) fail(`Unsupported type: ${type}`);
  return { type: "number", dimensionality: type === "number" ? "scalar" : "matrix" };
}
function metadata() {
  const functions = [];
  for (const file of readdirSync(join(root, "excel/src"))
    .filter((f) => f.endsWith(".ts"))
    .sort()) {
    const source = read(`excel/src/${file}`);
    const aliases = new Map(
      [...source.matchAll(/type (\w+)(?:<T>)? = ([\s\S]*?);/g)].map((m) => [m[1], m[2]]),
    );
    function signature(type) {
      const [, name, arg] = /^(\w+)(?:<(.+)>)?$/.exec(type.trim()) ?? [];
      const body = aliases.get(name) ?? fail(`Unknown signature ${type}`);
      const expanded = body.replace(/\bT\b/g, arg ?? "number");
      if (!expanded.trim().startsWith("(")) return signature(expanded);
      return expanded
        .replace(/\.\.\.Parameters<(\w+(?:<\w+>)?)>/g, (_, nested) => {
          const value = signature(nested);
          return value.slice(value.indexOf("(") + 1, value.lastIndexOf(")"));
        })
        .replace(/\.\.\.args:\s*\[([\s\S]*)\]/, "$1");
    }
    for (const match of source.matchAll(
      /\/\*\*([\s\S]*?)\*\/\s*export (function|const) (\w+)([\s\S]*?)(?=\{|= \()/g,
    )) {
      const doc = match[1].replace(/^\s*\* ?/gm, "").trim();
      if (!doc.includes("@customfunction")) continue;
      const id = /@customfunction\s+(\w+)/.exec(doc)?.[1] ?? fail(`Missing id: ${match[3]}`);
      const description = doc.split("@")[0].trim();
      if (!description) fail(`${id}: missing description`);
      const sig = match[2] === "function" ? match[4] : signature(match[4].trim().slice(1));
      const end = sig.lastIndexOf(")");
      const types = sig
        .slice(sig.indexOf("(") + 1, end)
        .split(",")
        .map((p) => p.trim())
        .filter(Boolean)
        .map((p) => shape(p.split(":")[1].trim()));
      const parameters = [...doc.matchAll(/@param\s+(\w+)\s*([^@]*)/g)].map((p, i) => {
        if (!p[2].trim()) fail(`${id}: @param ${p[1]} needs text`);
        return { name: p[1], description: p[2].trim(), ...types[i] };
      });
      if (parameters.length !== types.length) fail(`${id}: parameter count differs`);
      const resultType = sig
        .slice(end + 1)
        .replace(/^\s*(?::|=>)\s*/, "")
        .trim();
      functions.push({ id, name: id, description, parameters, result: shape(resultType) });
    }
  }
  if (new Set(functions.map((f) => f.id)).size !== functions.length) fail("Duplicate function id");
  return JSON.stringify({ functions }, null, 2) + "\n";
}
function functionsJson(check) {
  const expected = metadata(),
    file = join(root, "excel/generated/functions.json");
  if (!check) {
    mkdirSync(dirname(file), { recursive: true });
    writeFileSync(file, expected);
    return;
  }
  const actual = existsSync(file) ? readFileSync(file, "utf8") : "";
  if (actual === expected) return;
  const lines = expected.split("\n"),
    old = actual.split("\n");
  const difference = lines.findIndex((line, n) => line !== old[n]);
  const i = difference < 0 ? lines.length : difference;
  const id =
    [...expected.slice(0, lines.slice(0, i + 1).join("\n").length).matchAll(/"id": "([^"]+)"/g)].at(
      -1,
    )?.[1] ?? "metadata";
  fail(
    `${id}: functions.json differs at line ${i + 1}: expected ${lines[i] ?? "<EOF>"}, got ${old[i] ?? "<EOF>"}`,
  );
}
// A closed XML subset suffices for this manifest: elements, quoted attributes, comments and text.
function checkXml(xml) {
  const stack = [];
  let roots = 0;
  const tokens = xml.match(/<!--[\s\S]*?-->|<\?[\s\S]*?\?>|<[^>]*>|[^<]+/g) ?? [];
  if (tokens.join("") !== xml) fail("Invalid XML token");
  for (const token of tokens) {
    if (token.startsWith("<!--") || token.startsWith("<?")) continue;
    if (!token.startsWith("<")) {
      if (
        (!stack.length && token.trim()) ||
        /&(?!(?:amp|lt|gt|quot|apos|#\d+|#x[\da-fA-F]+);)/.test(token)
      )
        fail("Invalid XML text");
      continue;
    }
    const closing = /^<\/([\w:.-]+)\s*>$/.exec(token);
    if (closing) {
      if (stack.pop() !== closing[1]) fail("Invalid XML nesting");
      continue;
    }
    const opening = /^<([\w:.-]+)((?:\s+[\w:.-]+="[^"<>]*")*)\s*\/?\s*>$/.exec(token);
    if (!opening) fail("Invalid XML element");
    if (!stack.length && ++roots > 1) fail("Invalid XML roots");
    const attrs = [...opening[2].matchAll(/([\w:.-]+)="/g)].map((a) => a[1]);
    if (new Set(attrs).size !== attrs.length) fail("Invalid XML attributes");
    if (!token.endsWith("/>")) stack.push(opening[1]);
  }
  if (stack.length || roots !== 1) fail("Invalid XML document");
}
const assets = ["excel/src/functions.html", "excel/generated/functions.json", "excel/manifest.xml"];
function checkManifest() {
  const xml = read("excel/manifest.xml");
  checkXml(xml);
  if (!/<Id>[\da-f]{8}(?:-[\da-f]{4}){3}-[\da-f]{12}<\/Id>/i.test(xml)) fail("Invalid GUID Id");
  const version = JSON.parse(read("excel/package.json")).version + ".0";
  if (!xml.includes(`<Version>${version}</Version>`)) fail("Version differs from package.json");
  const namespace = /<Namespace resid="([^"]+)"\s*\/>/.exec(xml)?.[1];
  if (!namespace || !xml.includes(`id="${namespace}" DefaultValue="THINFILM"`))
    fail("Wrong namespace");
  const outputs = new Set([
    ...assets,
    "excel/src/register.js",
    "excel/src/functions.js",
    "excel/src/engine.js",
    "wasm/js/thinfilm.js",
    "excel/src/thinfilm.wasm",
  ]);
  for (const url of xml.matchAll(/https?:\/\/[^"<\s]+/g)) {
    if (
      url[0].startsWith("http://schemas.microsoft.com/") ||
      url[0] === "http://www.w3.org/2001/XMLSchema-instance"
    )
      continue;
    const parsed = new URL(url[0]),
      file = parsed.pathname.slice(1);
    if (parsed.origin !== "https://localhost:3000" || !outputs.has(file))
      fail(`Missing build resource: ${url[0]}`);
    const source =
      file.endsWith(".js") && file.startsWith("excel/src/") ? file.slice(0, -3) + ".ts" : file;
    if (!file.endsWith(".wasm") && !existsSync(join(root, source)))
      fail(`Missing resource: ${file}`);
  }
}
function build(out) {
  checkManifest();
  functionsJson(true);
  const dest = resolve(root, out);
  mkdirSync(dest, { recursive: true });
  execFileSync(
    "tsc",
    ["-p", "excel/tsconfig.json", "--noEmit", "false", "--rootDir", ".", "--outDir", dest],
    { cwd: root, stdio: "inherit" },
  );
  for (const file of [...assets, "wasm/js/thinfilm.js"]) {
    mkdirSync(dirname(join(dest, file)), { recursive: true });
    copyFileSync(join(root, file), join(dest, file));
  }
  const wasm = join(root, "target/wasm/thinfilm.wasm");
  if (existsSync(wasm)) copyFileSync(wasm, join(dest, "excel/src/thinfilm.wasm"));
  else console.log("SKIPPED: thinfilm.wasm is not built; build the wasm target before sideloading");
}
try {
  const [command, arg] = process.argv.slice(2);
  if (command === "functions-json") functionsJson(arg === "--check");
  else if (command === "check-manifest") checkManifest();
  else if (command === "build" && arg) build(arg);
  else fail("Usage: addin.mjs functions-json [--check] | check-manifest | build <out>");
} catch (error) {
  console.error(error.message);
  process.exitCode = 1;
}
