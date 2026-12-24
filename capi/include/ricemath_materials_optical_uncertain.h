/* Optional uncertainty interface of ricemath-materials-optical (C99 and C++11).
 * This header includes the plain header, which is unchanged; a caller that
 * wants no uncertainty types includes only ricemath_materialsoptical.h.
 *
 * Measured input: value and std_dev (a standard deviation, finite and not
 * negative). Measured output: value, std_dev and an int32_t note.
 * Layouts are frozen: double: input 16 bytes (value 0, std_dev 8), output 24
 * bytes (value 0, std_dev 8, note 16); float: input 8 bytes (value 0,
 * std_dev 4), output 12 bytes (value 0, std_dev 4, note 8).
 *
 * Note encoding: 0 is no warning; otherwise note = kind + 256 * (zero-based
 * input position + 1), with kind 1 near_limit (the two-standard-deviation
 * interval crosses a limit or seam) and kind 2 unavailable (no finite single
 * linear uncertainty; std_dev is not a usable number).
 * OBLIGATION: a caller must inspect the note of every output before it uses
 * std_dev. A note that is not 0 qualifies or withdraws the uncertainty.
 * rm_materials_optical_note_text returns static text for a note; the caller
 * does not free it. Status and error numbers are those of the plain header.
 *
 * Each measured type has its own guard, so that another header may define the
 * same layout under the same guard and both headers can be included in any
 * order.
 */
#ifndef RICEMATH_MATERIALS_OPTICAL_UNCERTAIN_H
#define RICEMATH_MATERIALS_OPTICAL_UNCERTAIN_H
#include "ricemath_materialsoptical.h"
#ifdef __cplusplus
extern "C" {
#endif
#define RM_MATERIALS_OPTICAL_NOTE_NONE 0
#define RM_MATERIALS_OPTICAL_NOTE_NEAR_LIMIT 1
#define RM_MATERIALS_OPTICAL_NOTE_UNAVAILABLE 2
#ifndef RM_MEASURED_F64_DEFINED
#define RM_MEASURED_F64_DEFINED
typedef struct { double value; double std_dev; } RmMeasured;
typedef struct { double value; double std_dev; int32_t note; } RmMeasuredOut;
#endif
#ifndef RM_MEASURED_F32_DEFINED
#define RM_MEASURED_F32_DEFINED
typedef struct { float value; float std_dev; } RmMeasured_f32;
typedef struct { float value; float std_dev; int32_t note; } RmMeasuredOut_f32;
#endif
#ifndef RM_MEASURED_RESULTS_DEFINED
#define RM_MEASURED_RESULTS_DEFINED
/* Result structs of measured calls with more than one output. */
typedef struct { RmMeasuredOut re; RmMeasuredOut im; } RmMeasuredComplexOut;
typedef struct { RmMeasuredOut n; RmMeasuredOut dn; RmMeasuredOut d2n; } RmMeasuredDerivativesOut;
typedef struct { RmMeasuredOut_f32 re; RmMeasuredOut_f32 im; } RmMeasuredComplexOut_f32;
typedef struct { RmMeasuredOut_f32 n; RmMeasuredOut_f32 dn; RmMeasuredOut_f32 d2n; } RmMeasuredDerivativesOut_f32;
#endif
/* Static nul-terminated text for a note; unknown notes give "unknown note". */
const char *rm_materials_optical_note_text(int32_t note);
/* BEGIN propagate declarations */
/* Correlated propagation (lower-level interface), double precision only.
 * value[N] and std_dev[N] are the nominal inputs and their standard deviations in plain
 * argument order. corr is NULL (independent inputs) or a row-major N x N matrix (finite,
 * symmetric, positive semidefinite, unit diagonal). The outputs are out_value[K],
 * out_std_dev[K], out_note[K] and optional row-major out_grad[K * N] (NULL is accepted);
 * the error detail comes last and may be NULL. Outputs of a failed call are not changed.
 * An output with note 2 (unavailable) has NaN value, NaN std_dev and NaN gradient; the
 * other outputs of the call are still valid. Complex results have K = 2 (re, im);
 * conrady_derivatives has K = 3 (n, dn, d2n). A std_dev error names the field std_dev. */
/* Propagated uncertainty of `absorption_coefficient(k, lambda)`. */
int32_t rm_materials_optical_absorption_coefficient_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, RmMaterialsopticalErrorDetail *detail);
/* Propagated uncertainty of `extinction_coefficient(alpha, lambda)`. */
int32_t rm_materials_optical_extinction_coefficient_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, RmMaterialsopticalErrorDetail *detail);
/* Propagated uncertainty of `photon_energy_ev(lambda_um)`. */
int32_t rm_materials_optical_photon_energy_ev_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, RmMaterialsopticalErrorDetail *detail);
/* Propagated uncertainty of `wavelength_um(energy_ev)`. */
int32_t rm_materials_optical_wavelength_um_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, RmMaterialsopticalErrorDetail *detail);
/* Propagated uncertainty of `wavenumber_per_cm(lambda_um)`. */
int32_t rm_materials_optical_wavenumber_per_cm_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, RmMaterialsopticalErrorDetail *detail);
/* Propagated uncertainty of `wavelength_from_wavenumber_um(wavenumber_per_cm)`. */
int32_t rm_materials_optical_wavelength_from_wavenumber_um_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, RmMaterialsopticalErrorDetail *detail);
/* Propagated uncertainty of `frequency_thz(lambda_um)`. */
int32_t rm_materials_optical_frequency_thz_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, RmMaterialsopticalErrorDetail *detail);
/* Propagated uncertainty of `wavelength_from_frequency_um(frequency_thz)`. */
int32_t rm_materials_optical_wavelength_from_frequency_um_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, RmMaterialsopticalErrorDetail *detail);
/* Propagated uncertainty of `permittivity_from_nk(n, k)`; outputs are re, im. */
int32_t rm_materials_optical_permittivity_from_nk_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, RmMaterialsopticalErrorDetail *detail);
/* Propagated uncertainty of `nk_from_permittivity(eps)`; inputs are eps.re and eps.im, outputs are n, k. */
int32_t rm_materials_optical_nk_from_permittivity_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, RmMaterialsopticalErrorDetail *detail);
/* Propagated uncertainty of `drude`; outputs `re` and `im`. */
int32_t rm_materials_optical_drude_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, RmMaterialsopticalErrorDetail *detail);
/* Propagated uncertainty of `tauc_lorentz`; outputs `re` and `im`. */
int32_t rm_materials_optical_tauc_lorentz_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, RmMaterialsopticalErrorDetail *detail);
/* Propagated uncertainty of `conrady(lambda, a, b, c)`. */
int32_t rm_materials_optical_conrady_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, RmMaterialsopticalErrorDetail *detail);
/* Propagated uncertainty of `conrady_derivatives`; outputs `n`, `dn` and `d2n`. */
int32_t rm_materials_optical_conrady_derivatives_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, RmMaterialsopticalErrorDetail *detail);
/* Propagated uncertainty of `group_index(lambda, n, dn_dlambda)`. */
int32_t rm_materials_optical_group_index_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, RmMaterialsopticalErrorDetail *detail);
/* Propagated uncertainty of `group_velocity_dispersion(lambda, d2n_dlambda2)`. */
int32_t rm_materials_optical_group_velocity_dispersion_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, RmMaterialsopticalErrorDetail *detail);
/* Propagated uncertainty of `dispersion_parameter(lambda, d2n_dlambda2)`. */
int32_t rm_materials_optical_dispersion_parameter_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, RmMaterialsopticalErrorDetail *detail);
/* Propagated uncertainty of `abbe_number(n_d, n_f, n_c)`. */
int32_t rm_materials_optical_abbe_number_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, RmMaterialsopticalErrorDetail *detail);
/* Propagated uncertainty of refractive_index(material, lambda_um); the material comes first. */
int32_t rm_materials_optical_refractive_index_propagate(const RmMaterialsopticalMaterial *material, const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, RmMaterialsopticalErrorDetail *detail);
/* END propagate declarations */
/* BEGIN measured declarations */
/* Measured calls: plain parameter order, each real input a measured pair, one measured
 * output or a result struct of measured fields, error detail last (may be NULL). Required
 * pointers (out,
 * material) are checked first. A bad std_dev names the field std_dev; a nominal error is the plain
 * error. A failed call leaves *out unchanged. Complex results have fields re and im;
 * conrady_derivatives has n, dn and d2n. An output with note kind 2 has NaN value and std_dev; the
 * other fields are still valid. A call whose only output is unavailable reports an error. */
/* Measured `absorption_coefficient(k, lambda)`. */
int32_t rm_materials_optical_absorption_coefficient_u(RmMeasured k, RmMeasured lambda, RmMeasuredOut *out, RmMaterialsopticalErrorDetail *detail);
/* Measured `absorption_coefficient(k, lambda)`. */
int32_t rm_materials_optical_absorption_coefficient_f32_u(RmMeasured_f32 k, RmMeasured_f32 lambda, RmMeasuredOut_f32 *out, RmMaterialsopticalErrorDetail *detail);
/* Measured `extinction_coefficient(alpha, lambda)`. */
int32_t rm_materials_optical_extinction_coefficient_u(RmMeasured alpha, RmMeasured lambda, RmMeasuredOut *out, RmMaterialsopticalErrorDetail *detail);
/* Measured `extinction_coefficient(alpha, lambda)`. */
int32_t rm_materials_optical_extinction_coefficient_f32_u(RmMeasured_f32 alpha, RmMeasured_f32 lambda, RmMeasuredOut_f32 *out, RmMaterialsopticalErrorDetail *detail);
/* Measured `photon_energy_ev(lambda_um)`. */
int32_t rm_materials_optical_photon_energy_ev_u(RmMeasured lambda_um, RmMeasuredOut *out, RmMaterialsopticalErrorDetail *detail);
/* Measured `photon_energy_ev(lambda_um)`. */
int32_t rm_materials_optical_photon_energy_ev_f32_u(RmMeasured_f32 lambda_um, RmMeasuredOut_f32 *out, RmMaterialsopticalErrorDetail *detail);
/* Measured `wavelength_um(energy_ev)`. */
int32_t rm_materials_optical_wavelength_um_u(RmMeasured energy_ev, RmMeasuredOut *out, RmMaterialsopticalErrorDetail *detail);
/* Measured `wavelength_um(energy_ev)`. */
int32_t rm_materials_optical_wavelength_um_f32_u(RmMeasured_f32 energy_ev, RmMeasuredOut_f32 *out, RmMaterialsopticalErrorDetail *detail);
/* Measured `wavenumber_per_cm(lambda_um)`. */
int32_t rm_materials_optical_wavenumber_per_cm_u(RmMeasured lambda_um, RmMeasuredOut *out, RmMaterialsopticalErrorDetail *detail);
/* Measured `wavenumber_per_cm(lambda_um)`. */
int32_t rm_materials_optical_wavenumber_per_cm_f32_u(RmMeasured_f32 lambda_um, RmMeasuredOut_f32 *out, RmMaterialsopticalErrorDetail *detail);
/* Measured `wavelength_from_wavenumber_um(wavenumber_per_cm)`. */
int32_t rm_materials_optical_wavelength_from_wavenumber_um_u(RmMeasured wavenumber_per_cm, RmMeasuredOut *out, RmMaterialsopticalErrorDetail *detail);
/* Measured `wavelength_from_wavenumber_um(wavenumber_per_cm)`. */
int32_t rm_materials_optical_wavelength_from_wavenumber_um_f32_u(RmMeasured_f32 wavenumber_per_cm, RmMeasuredOut_f32 *out, RmMaterialsopticalErrorDetail *detail);
/* Measured `frequency_thz(lambda_um)`. */
int32_t rm_materials_optical_frequency_thz_u(RmMeasured lambda_um, RmMeasuredOut *out, RmMaterialsopticalErrorDetail *detail);
/* Measured `frequency_thz(lambda_um)`. */
int32_t rm_materials_optical_frequency_thz_f32_u(RmMeasured_f32 lambda_um, RmMeasuredOut_f32 *out, RmMaterialsopticalErrorDetail *detail);
/* Measured `wavelength_from_frequency_um(frequency_thz)`. */
int32_t rm_materials_optical_wavelength_from_frequency_um_u(RmMeasured frequency_thz, RmMeasuredOut *out, RmMaterialsopticalErrorDetail *detail);
/* Measured `wavelength_from_frequency_um(frequency_thz)`. */
int32_t rm_materials_optical_wavelength_from_frequency_um_f32_u(RmMeasured_f32 frequency_thz, RmMeasuredOut_f32 *out, RmMaterialsopticalErrorDetail *detail);
/* Measured `permittivity_from_nk(n, k)`. */
int32_t rm_materials_optical_permittivity_from_nk_u(RmMeasured n, RmMeasured k, RmMeasuredComplexOut *out, RmMaterialsopticalErrorDetail *detail);
/* Measured `permittivity_from_nk(n, k)`. */
int32_t rm_materials_optical_permittivity_from_nk_f32_u(RmMeasured_f32 n, RmMeasured_f32 k, RmMeasuredComplexOut_f32 *out, RmMaterialsopticalErrorDetail *detail);
/* Measured `nk_from_permittivity(eps)`; inputs are eps.re and eps.im. */
int32_t rm_materials_optical_nk_from_permittivity_u(RmMeasured eps_re, RmMeasured eps_im, RmMeasuredComplexOut *out, RmMaterialsopticalErrorDetail *detail);
/* Measured `nk_from_permittivity(eps)`; inputs are eps.re and eps.im. */
int32_t rm_materials_optical_nk_from_permittivity_f32_u(RmMeasured_f32 eps_re, RmMeasured_f32 eps_im, RmMeasuredComplexOut_f32 *out, RmMaterialsopticalErrorDetail *detail);
/* Measured `drude(omega, eps_inf, omega_p, gamma)`. */
int32_t rm_materials_optical_drude_u(RmMeasured omega, RmMeasured eps_inf, RmMeasured omega_p, RmMeasured gamma, RmMeasuredComplexOut *out, RmMaterialsopticalErrorDetail *detail);
/* Measured `drude(omega, eps_inf, omega_p, gamma)`. */
int32_t rm_materials_optical_drude_f32_u(RmMeasured_f32 omega, RmMeasured_f32 eps_inf, RmMeasured_f32 omega_p, RmMeasured_f32 gamma, RmMeasuredComplexOut_f32 *out, RmMaterialsopticalErrorDetail *detail);
/* Measured `tauc_lorentz(energy, eps_inf, a, e0, c, eg)`. */
int32_t rm_materials_optical_tauc_lorentz_u(RmMeasured energy, RmMeasured eps_inf, RmMeasured a, RmMeasured e0, RmMeasured c, RmMeasured eg, RmMeasuredComplexOut *out, RmMaterialsopticalErrorDetail *detail);
/* Measured `tauc_lorentz(energy, eps_inf, a, e0, c, eg)`. */
int32_t rm_materials_optical_tauc_lorentz_f32_u(RmMeasured_f32 energy, RmMeasured_f32 eps_inf, RmMeasured_f32 a, RmMeasured_f32 e0, RmMeasured_f32 c, RmMeasured_f32 eg, RmMeasuredComplexOut_f32 *out, RmMaterialsopticalErrorDetail *detail);
/* Measured `conrady(lambda, a, b, c)`. */
int32_t rm_materials_optical_conrady_u(RmMeasured lambda, RmMeasured a, RmMeasured b, RmMeasured c, RmMeasuredOut *out, RmMaterialsopticalErrorDetail *detail);
/* Measured `conrady(lambda, a, b, c)`. */
int32_t rm_materials_optical_conrady_f32_u(RmMeasured_f32 lambda, RmMeasured_f32 a, RmMeasured_f32 b, RmMeasured_f32 c, RmMeasuredOut_f32 *out, RmMaterialsopticalErrorDetail *detail);
/* Measured `conrady_derivatives(lambda, a, b, c)`; fields n, dn, d2n. */
int32_t rm_materials_optical_conrady_derivatives_u(RmMeasured lambda, RmMeasured a, RmMeasured b, RmMeasured c, RmMeasuredDerivativesOut *out, RmMaterialsopticalErrorDetail *detail);
/* Measured `conrady_derivatives(lambda, a, b, c)`; fields n, dn, d2n. */
int32_t rm_materials_optical_conrady_derivatives_f32_u(RmMeasured_f32 lambda, RmMeasured_f32 a, RmMeasured_f32 b, RmMeasured_f32 c, RmMeasuredDerivativesOut_f32 *out, RmMaterialsopticalErrorDetail *detail);
/* Measured `group_index(lambda, n, dn_dlambda)`. */
int32_t rm_materials_optical_group_index_u(RmMeasured lambda, RmMeasured n, RmMeasured dn_dlambda, RmMeasuredOut *out, RmMaterialsopticalErrorDetail *detail);
/* Measured `group_index(lambda, n, dn_dlambda)`. */
int32_t rm_materials_optical_group_index_f32_u(RmMeasured_f32 lambda, RmMeasured_f32 n, RmMeasured_f32 dn_dlambda, RmMeasuredOut_f32 *out, RmMaterialsopticalErrorDetail *detail);
/* Measured `group_velocity_dispersion(lambda, d2n_dlambda2)`. */
int32_t rm_materials_optical_group_velocity_dispersion_u(RmMeasured lambda, RmMeasured d2n_dlambda2, RmMeasuredOut *out, RmMaterialsopticalErrorDetail *detail);
/* Measured `group_velocity_dispersion(lambda, d2n_dlambda2)`. */
int32_t rm_materials_optical_group_velocity_dispersion_f32_u(RmMeasured_f32 lambda, RmMeasured_f32 d2n_dlambda2, RmMeasuredOut_f32 *out, RmMaterialsopticalErrorDetail *detail);
/* Measured `dispersion_parameter(lambda, d2n_dlambda2)`. */
int32_t rm_materials_optical_dispersion_parameter_u(RmMeasured lambda, RmMeasured d2n_dlambda2, RmMeasuredOut *out, RmMaterialsopticalErrorDetail *detail);
/* Measured `dispersion_parameter(lambda, d2n_dlambda2)`. */
int32_t rm_materials_optical_dispersion_parameter_f32_u(RmMeasured_f32 lambda, RmMeasured_f32 d2n_dlambda2, RmMeasuredOut_f32 *out, RmMaterialsopticalErrorDetail *detail);
/* Measured `abbe_number(n_d, n_f, n_c)`. */
int32_t rm_materials_optical_abbe_number_u(RmMeasured n_d, RmMeasured n_f, RmMeasured n_c, RmMeasuredOut *out, RmMaterialsopticalErrorDetail *detail);
/* Measured `abbe_number(n_d, n_f, n_c)`. */
int32_t rm_materials_optical_abbe_number_f32_u(RmMeasured_f32 n_d, RmMeasured_f32 n_f, RmMeasured_f32 n_c, RmMeasuredOut_f32 *out, RmMaterialsopticalErrorDetail *detail);
/* Measured `refractive_index(material, lambda_um)`; the material comes first. */
int32_t rm_materials_optical_refractive_index_u(const RmMaterialsopticalMaterial *material, RmMeasured lambda_um, RmMeasuredOut *out, RmMaterialsopticalErrorDetail *detail);
/* Measured `refractive_index(material, lambda_um)`; the material comes first. */
int32_t rm_materials_optical_refractive_index_f32_u(const RmMaterialsopticalMaterial *material, RmMeasured_f32 lambda_um, RmMeasuredOut_f32 *out, RmMaterialsopticalErrorDetail *detail);
/* END measured declarations */
#ifdef __cplusplus
}
#endif
#endif
