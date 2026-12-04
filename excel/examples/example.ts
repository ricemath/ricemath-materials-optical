import { readFile } from "node:fs/promises";
import { load } from "../../wasm/js/materials-optical.js";
import { setEngine } from "../src/engine.ts";
import * as f from "../src/functions.ts";

const path = process.argv[2];
if (!path) throw new Error("Usage: node excel/examples/example.ts <module.wasm>");
setEngine(await load(await readFile(path)));

type Cell = number | number[][];
function show(formula: string, evaluate: () => Cell): void {
  let result: string;
  try {
    const value = evaluate();
    result =
      typeof value === "number"
        ? value.toPrecision(12)
        : value
            .map((row: number[]): string =>
              row.map((n: number): string => n.toPrecision(12)).join(", "),
            )
            .join("; ");
  } catch (error: unknown) {
    if (!(error instanceof Error) || !("code" in error)) throw error;
    result = `${String(error.code)} (${error.message})`;
  }
  console.log(`${formula} | ${result}`);
}

console.log("Formula | Cell value (12 significant digits; spilled cells separated by commas)");
show("=MATOPTICAL.CAUCHY(2,1.5,{0.25,-2})", (): Cell => f.cauchy(2, 1.5, [[0.25, -2]]));
show("=MATOPTICAL.SELLMEIER(2,0,{1.25,1})", (): Cell => f.sellmeier(2, 0, [[1.25, 1]]));
show("=MATOPTICAL.PHOTON_ENERGY_EV(0.5)", (): Cell => f.photon_energy_ev(0.5));
show("=MATOPTICAL.GROUP_INDEX(1,1.5,-0.1)", (): Cell => f.group_index(1, 1.5, -0.1));
show("=MATOPTICAL.DRUDE(1,1,2,0.1)", (): Cell => f.drude(1, 1, 2, 0.1));
show("=MATOPTICAL.PHOTON_ENERGY_EV(0)", (): Cell => f.photon_energy_ev(0));
show("=MATOPTICAL.HERZBERGER(2,{1})", (): Cell => f.herzberger(2, [[1]]));
