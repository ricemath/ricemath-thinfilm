import { createRequire } from "node:module";
import os from "node:os";
import path from "node:path";
import { fileURLToPath } from "node:url";

const tools =
  process.env.RICEMATH_JS_TOOLS ?? path.join(os.homedir(), ".local/share/ricemath-js-tools");
const require = createRequire(path.join(tools, "node_modules", "_"));
const tseslint = require("typescript-eslint");
const ts = require("typescript");
const here = path.dirname(fileURLToPath(import.meta.url));
const configPath = path.join(here, "tsconfig.json");
const config = ts.readConfigFile(configPath, ts.sys.readFile);
const parsed = ts.parseJsonConfigFileContent(config.config, ts.sys, here);
const program = ts.createProgram(
  [...parsed.fileNames, ...ts.sys.readDirectory(path.join(here, "tests"), [".ts"])],
  {
    ...parsed.options,
    types: ["node"],
    typeRoots: [path.join(tools, "node_modules/@types")],
  },
);

export default tseslint.config(
  ...tseslint.configs.strictTypeChecked,
  ...tseslint.configs.stylisticTypeChecked,
  {
    files: ["excel/src/**/*.ts", "excel/tests/**/*.ts"],
    languageOptions: {
      parserOptions: {
        programs: [program],
        tsconfigRootDir: here,
      },
    },
    rules: {
      "no-warning-comments": [
        "error",
        { terms: ["todo", "fixme", "xxx", "hack"], location: "anywhere" },
      ],
      "@typescript-eslint/explicit-function-return-type": "error",
      "max-lines-per-function": ["error", 80],
      complexity: ["error", 20],
    },
  },
);
