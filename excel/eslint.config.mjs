import { createRequire } from "node:module";
import { homedir } from "node:os";
import { resolve } from "node:path";
import { fileURLToPath } from "node:url";

const require = createRequire(
  resolve(
    process.env.RICEMATH_JS_TOOLS ?? `${homedir()}/.local/share/ricemath-js-tools`,
    "package.json",
  ),
);
const tseslint = require("typescript-eslint");
const ts = require("typescript");
const root = fileURLToPath(new URL(".", import.meta.url));
const program = ts.createProgram({
  rootNames: [
    resolve(root, "src/engine.ts"),
    resolve(root, "src/functions.ts"),
    resolve(root, "src/functions_u.ts"),
    ...ts.sys.readDirectory(resolve(root, "tests"), [".ts"]),
  ],
  options: {
    ...ts.getParsedCommandLineOfConfigFile(
      resolve(root, "tsconfig.json"),
      {},
      {
        ...ts.sys,
        onUnRecoverableConfigFileDiagnostic: (diagnostic) => {
          throw new Error(ts.flattenDiagnosticMessageText(diagnostic.messageText, "\n"));
        },
      },
    ).options,
    types: ["node"],
    typeRoots: [resolve(require.resolve("@types/node/package.json"), "../..")],
  },
});

export default tseslint.config({
  files: ["excel/src/**/*.ts", "excel/tests/**/*.ts"],
  extends: [...tseslint.configs.strictTypeChecked, ...tseslint.configs.stylisticTypeChecked],
  languageOptions: { parserOptions: { programs: [program], tsconfigRootDir: root } },
  rules: {
    "no-warning-comments": "error",
    "@typescript-eslint/explicit-function-return-type": "error",
    "max-lines-per-function": ["error", 80],
    complexity: ["error", 20],
  },
});
