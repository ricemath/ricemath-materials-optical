import * as functions from "../../src/functions.ts";

type Argument = number | string | number[][];
type Cell = number | string | boolean;
type Callable = (...args: Argument[]) => Cell | Cell[][];

/** Split text at the commas that are not inside braces, quotes or brackets. */
function splitTop(text: string, separator: string): string[] {
  const parts: string[] = [];
  let depth = 0;
  let quoted = false;
  let start = 0;
  for (let i = 0; i < text.length; i++) {
    const ch = text.charAt(i);
    if (ch === '"') quoted = !quoted;
    else if (!quoted && (ch === "{" || ch === "(")) depth++;
    else if (!quoted && (ch === "}" || ch === ")")) depth--;
    else if (!quoted && depth === 0 && ch === separator) {
      parts.push(text.slice(start, i));
      start = i + 1;
    }
  }
  parts.push(text.slice(start));
  return parts;
}

/** Read one argument: a number, an array constant, or text joined with & and CHAR(10). */
function parseArgument(text: string): Argument {
  const t = text.trim();
  if (t.startsWith("{")) {
    return splitTop(t.slice(1, -1), ";").map((row: string): number[] =>
      splitTop(row, ",").map((c: string): number => Number(c.trim())),
    );
  }
  if (t.startsWith('"')) {
    return splitTop(t, "&")
      .map((piece: string): string => {
        const p = piece.trim();
        if (p === "CHAR(10)") return "\n";
        if (p.startsWith('"') && p.endsWith('"')) return p.slice(1, -1);
        throw new Error(`bad text piece: ${p}`);
      })
      .join("");
  }
  const value = Number(t);
  if (Number.isNaN(value)) throw new Error(`bad number: ${t}`);
  return value;
}

function show(cell: Cell): string {
  if (typeof cell === "number") return cell.toPrecision(12);
  if (typeof cell === "boolean") return cell ? "TRUE" : "FALSE";
  return cell;
}

/** Run one worksheet formula such as =MATOPTICAL.CAUCHY(2,1.5,{0.25,-2}) and print its cell value. */
export function evaluateFormula(formula: string): string {
  const match = /^=MATOPTICAL\.([A-Z0-9_]+)\((.*)\)$/su.exec(formula.trim());
  if (!match) throw new Error(`not a MATOPTICAL formula: ${formula}`);
  const name = (match[1] ?? "").toLowerCase();
  const fn = (functions as unknown as Record<string, Callable | undefined>)[name];
  if (typeof fn !== "function") throw new Error(`unknown function: ${name}`);
  const args = splitTop(match[2] ?? "", ",").map(parseArgument);
  try {
    const value = fn(...args);
    if (typeof value !== "object") return show(value);
    return value.map((row: Cell[]): string => row.map(show).join(", ")).join("; ");
  } catch (error: unknown) {
    if (!(error instanceof Error) || !("code" in error)) throw error;
    return `${String(error.code)} (${error.message})`;
  }
}

/** Find each example line "=MATOPTICAL.X(...) | value" in the text blocks of a page section. */
export function exampleLines(section: string): { formula: string; value: string }[] {
  const out: { formula: string; value: string }[] = [];
  for (const block of section.matchAll(/```text\n([\s\S]*?)\n```/gu)) {
    for (const line of (block[1] ?? "").split("\n")) {
      const at = line.indexOf(" | ");
      if (line.startsWith("=MATOPTICAL.") && at > 0) {
        out.push({ formula: line.slice(0, at), value: line.slice(at + 3) });
      }
    }
  }
  return out;
}
