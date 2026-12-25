import * as f from "./functions.ts";
import * as u from "./functions_u.ts";
import { setEngine, setErrorFactory } from "./engine.ts";
import { load } from "../../wasm/js/materials-optical.js";

// Ambient declarations for the parts of Office.js used here (no typings package).
declare const Office: { onReady(): Promise<unknown> };
declare const ErrorCode: { invalidNumber: unknown; notAvailable: unknown; invalidValue: unknown };
declare const CustomFunctions: {
  associate(id: string, fn: (...args: never[]) => unknown): void;
  Error: new (code: unknown, message?: string) => unknown;
};

/** Every custom function id of functions.json and its implementation. */
export const functionMap: Record<string, (...args: never[]) => unknown> = {
  BRENDEL_BORMANN: f.brendel_bormann,
  CAUCHY: f.cauchy,
  CONRADY: f.conrady,
  HERZBERGER: f.herzberger,
  CAUCHY_DERIVATIVES: f.cauchy_derivatives,
  CONRADY_DERIVATIVES: f.conrady_derivatives,
  HERZBERGER_DERIVATIVES: f.herzberger_derivatives,
  GROUP_INDEX: f.group_index,
  GROUP_VELOCITY_DISPERSION: f.group_velocity_dispersion,
  DISPERSION_PARAMETER: f.dispersion_parameter,
  ABBE_NUMBER: f.abbe_number,
  GAS: f.gas,
  GAS_DERIVATIVES: f.gas_derivatives,
  RETRO: f.retro,
  RETRO_DERIVATIVES: f.retro_derivatives,
  EXOTIC: f.exotic,
  EXOTIC_DERIVATIVES: f.exotic_derivatives,
  PARSE_FORMULA: f.parse_formula,
  PARSE_TABULATED: f.parse_tabulated,
  NK_FROM_PERMITTIVITY: f.nk_from_permittivity,
  PERMITTIVITY_FROM_NK: f.permittivity_from_nk,
  ABSORPTION_COEFFICIENT: f.absorption_coefficient,
  PHOTON_ENERGY_EV: f.photon_energy_ev,
  WAVELENGTH_UM: f.wavelength_um,
  EXTINCTION_COEFFICIENT: f.extinction_coefficient,
  WAVENUMBER_PER_CM: f.wavenumber_per_cm,
  WAVELENGTH_FROM_WAVENUMBER_UM: f.wavelength_from_wavenumber_um,
  FREQUENCY_THZ: f.frequency_thz,
  WAVELENGTH_FROM_FREQUENCY_UM: f.wavelength_from_frequency_um,
  DRUDE: f.drude,
  LORENTZ: f.lorentz,
  DRUDE_LORENTZ: f.drude_lorentz,
  TAUC_LORENTZ: f.tauc_lorentz,
  POLYNOMIAL: f.polynomial,
  POLYNOMIAL_DERIVATIVES: f.polynomial_derivatives,
  SELLMEIER: f.sellmeier,
  SELLMEIER_DERIVATIVES: f.sellmeier_derivatives,
  SELLMEIER2: f.sellmeier2,
  FORMULA4: f.formula4,
  FORMULA4_DERIVATIVES: f.formula4_derivatives,
  EVALUATE: f.evaluate,
  MATERIAL: f.material,
  FIND: f.find,
  REFRACTIVE_INDEX: f.refractive_index,
  INTERPOLATE_NK: f.interpolate_nk,
  KK_EPS1: f.kk_eps1,
  CONRADY_U: u.conrady_u,
  CONRADY_DERIVATIVES_U: u.conrady_derivatives_u,
  GROUP_INDEX_U: u.group_index_u,
  GROUP_VELOCITY_DISPERSION_U: u.group_velocity_dispersion_u,
  DISPERSION_PARAMETER_U: u.dispersion_parameter_u,
  ABBE_NUMBER_U: u.abbe_number_u,
  PERMITTIVITY_FROM_NK_U: u.permittivity_from_nk_u,
  ABSORPTION_COEFFICIENT_U: u.absorption_coefficient_u,
  PHOTON_ENERGY_EV_U: u.photon_energy_ev_u,
  WAVELENGTH_UM_U: u.wavelength_um_u,
  EXTINCTION_COEFFICIENT_U: u.extinction_coefficient_u,
  WAVENUMBER_PER_CM_U: u.wavenumber_per_cm_u,
  WAVELENGTH_FROM_WAVENUMBER_UM_U: u.wavelength_from_wavenumber_um_u,
  FREQUENCY_THZ_U: u.frequency_thz_u,
  WAVELENGTH_FROM_FREQUENCY_UM_U: u.wavelength_from_frequency_um_u,
  DRUDE_U: u.drude_u,
  TAUC_LORENTZ_U: u.tauc_lorentz_u,
  REFRACTIVE_INDEX_U: u.refractive_index_u,
};

const codes = (): Record<string, unknown> => ({
  "#NUM!": ErrorCode.invalidNumber,
  "#N/A": ErrorCode.notAvailable,
  "#VALUE!": ErrorCode.invalidValue,
});

await Office.onReady();
{
  const response = await fetch(
    new URL("../../ricemath_materials_optical_wasm.wasm", import.meta.url),
  );
  setEngine(await load(await response.arrayBuffer()));
  setErrorFactory((code, message) => new CustomFunctions.Error(codes()[code], message));
  for (const [id, fn] of Object.entries(functionMap)) CustomFunctions.associate(id, fn);
}
