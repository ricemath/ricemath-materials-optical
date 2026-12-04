import { readFile } from "node:fs/promises";

export function numbers(bits: string): number[] {
  if (bits === "-") return [];
  return bits.split(",").map((hex): number => {
    const view = new DataView(new ArrayBuffer(8));
    view.setBigUint64(0, BigInt(`0x${hex}`));
    return view.getFloat64(0);
  });
}

export function bits(value: number): bigint {
  const view = new DataView(new ArrayBuffer(8));
  view.setFloat64(0, value);
  return view.getBigUint64(0);
}

export async function fields(path: string | URL): Promise<string[][]> {
  return (await readFile(path, "utf8"))
    .split(/\r?\n/u)
    .filter((line): boolean => line.length > 0 && !line.startsWith("#"))
    .map((line): string[] => line.split("\t"));
}

export async function fixtures(): Promise<string[][]> {
  const paths = ["fixtures/exact.tsv", "fixtures/values.tsv", "fixtures/values_f32.tsv"];
  for (const name of [
    "cauchy_derivatives",
    "forms_derivatives",
    "polynomial_derivatives",
    "optical_units",
    "tauc_lorentz",
    "kk_table",
  ]) {
    paths.push(`data/${name}.tsv`, `data/${name}_f32.tsv`);
  }
  const files = await Promise.all(
    paths.map(async (path): Promise<string[][]> =>
      (await fields(new URL(`../../../tests/${path}`, import.meta.url))).slice(1),
    ),
  );
  return files.flat();
}
