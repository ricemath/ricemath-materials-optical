import { readFile } from "node:fs/promises";
import { load } from "../../../wasm/js/materials-optical.js";
import { setEngine } from "../../src/engine.ts";
import * as f from "../../src/functions.ts";

type Arg = number | string | (number | string)[][];
type Fn = (...args: Arg[]) => unknown;

/** Split text at a separator that is not inside braces or quotes. */
function split(text: string, separator: string): string[] {
  const parts: string[] = [];
  let depth = 0;
  let quoted = false;
  let start = 0;
  for (let i = 0; i < text.length; i++) {
    const c = text[i];
    if (c === '"') quoted = !quoted;
    else if (!quoted && c === "{") depth++;
    else if (!quoted && c === "}") depth--;
    else if (!quoted && depth === 0 && c === separator) {
      parts.push(text.slice(start, i));
      start = i + 1;
    }
  }
  parts.push(text.slice(start));
  return parts;
}

function scalar(text: string): number | string {
  const t = text.trim();
  return t.startsWith('"') ? t.slice(1, -1).replaceAll("\\n", "\n") : Number(t);
}

function argument(text: string): Arg {
  const t = text.trim();
  if (!t.startsWith("{")) return scalar(t);
  return split(t.slice(1, -1), ";").map((row) => split(row, ",").map(scalar));
}

function cellText(cellValue: unknown): string {
  return typeof cellValue === "number" ? cellValue.toPrecision(12) : String(cellValue);
}

function show(value: unknown): string {
  if (typeof value === "number") return value.toPrecision(12);
  if (typeof value === "boolean") return value ? "TRUE" : "FALSE";
  if (Array.isArray(value)) {
    return (value as unknown[][]).map((row) => row.map(cellText).join(", ")).join("; ");
  }
  return String(value);
}

/** Load the wasm module that the gate built. */
export async function loadEngine(path: string): Promise<void> {
  setEngine(await load(await readFile(path)));
}

/** Evaluate a cell formula such as =MATOPTICAL.CAUCHY(2,1.5,{0.25,-2}) and print the cell value. */
export function cell(formula: string): string {
  const match = /^=MATOPTICAL\.([A-Z0-9_]+)\((.*)\)$/s.exec(formula.trim());
  if (!match) throw new Error(`not a MATOPTICAL formula: ${formula}`);
  const fn = (f as unknown as Record<string, Fn | undefined>)[(match[1] ?? "").toLowerCase()];
  if (!fn) throw new Error(`unknown function ${match[1] ?? ""}`);
  try {
    return show(fn(...split(match[2] ?? "", ",").map(argument)));
  } catch (error: unknown) {
    if (!(error instanceof Error) || !("code" in error)) throw error;
    return `${String((error as { code: unknown }).code)} (${error.message})`;
  }
}
