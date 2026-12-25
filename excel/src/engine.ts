import { MaterialsOpticalError, STATUS } from "../../wasm/js/materials-optical.js";
import type { Loaded } from "../../wasm/js/materials-optical.js";

export type ExcelErrorCode = "#NUM!" | "#N/A" | "#VALUE!";
type ErrorFactory = (code: ExcelErrorCode, message: string) => unknown;
let current: Loaded | undefined;
const defaultFactory: ErrorFactory = (code, message): Error =>
  Object.assign(new Error(message), { code });
let errorFactory = defaultFactory;

export function setEngine(value: Loaded): void {
  current = value;
}

export function engine(): Loaded {
  if (!current) throw new Error("Excel engine is not initialized");
  return current;
}

export function setErrorFactory(factory: ErrorFactory = defaultFactory): void {
  errorFactory = factory;
}

export function call<T>(fn: () => T): T {
  try {
    return fn();
  } catch (error: unknown) {
    if (!(error instanceof MaterialsOpticalError)) throw error;
    const kind = error.status & 255;
    const code = kind === STATUS.INVALID_INPUT || kind === STATUS.NO_VALUE ? "#NUM!" : "#VALUE!";
    throw errorFactory(code, `${error.input ? `${error.input}: ` : ""}${error.reason}`);
  }
}

/** An #N/A cell that carries the reason, for an output that is unavailable in a result row. */
export function errorCell(reason: string): string {
  return errorFactory("#N/A", reason) as string;
}
