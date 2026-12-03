#include "ricemath_materialsoptical.h"
#include <math.h>
#include <stddef.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>

typedef struct { unsigned checks; int failed; } Checks;

static void check(Checks *state, int passed, const char *name)
{
    state->checks++;
    if (!passed) {
        printf("FAIL: %s\n", name);
        state->failed = 1;
    }
}

#define CHECK(expr) check(state, (expr), #expr)
#define OFFSET(type, field, value) CHECK(offsetof(type, field) == (value))
#define CALL(name, suffix) rm_materialsoptical_##name##suffix
#define TYPE(name, suffix) RmMaterialsoptical##name##suffix
#define ERROR(expr, code_value, field_value, reason_value) do { \
    memset(&detail, 0xa5, sizeof detail); \
    CHECK((expr) == (code_value)); \
    check_detail(state, &detail, code_value, field_value, reason_value, #expr); \
} while (0)

static void check_detail(Checks *state, const RmMaterialsopticalErrorDetail *detail,
                         int32_t code, const char *field, const char *reason,
                         const char *name)
{
    check(state, detail->code == code, name);
    check(state, detail->set == 0, name);
    check(state, detail->expected == 0 && detail->found == 0 && detail->index == 0, name);
    check(state, detail->expected_value == 0 && detail->found_value == 0, name);
    check(state, memcmp(detail->field, field, strlen(field) + 1) == 0, name);
    check(state, memcmp(detail->reason, reason, strlen(reason) + 1) == 0, name);
}

static int bytes_equal(const void *buffer, size_t length, unsigned char value)
{
    const unsigned char *bytes = buffer;
    for (size_t i = 0; i < length; i++) {
        if (bytes[i] != value) {
            return 0;
        }
    }
    return 1;
}

static void fixed_layouts(Checks *state)
{
    CHECK(sizeof(RmMaterialsopticalErrorDetail) == 208);
    OFFSET(RmMaterialsopticalErrorDetail, code, 0);
    OFFSET(RmMaterialsopticalErrorDetail, set, 4);
    OFFSET(RmMaterialsopticalErrorDetail, expected, 8);
    OFFSET(RmMaterialsopticalErrorDetail, found, 16);
    OFFSET(RmMaterialsopticalErrorDetail, index, 24);
    OFFSET(RmMaterialsopticalErrorDetail, expected_value, 32);
    OFFSET(RmMaterialsopticalErrorDetail, found_value, 40);
    OFFSET(RmMaterialsopticalErrorDetail, field, 48);
    OFFSET(RmMaterialsopticalErrorDetail, reason, 80);
    CHECK(sizeof(RmMaterialsopticalMaterial) == 72);
    OFFSET(RmMaterialsopticalMaterial, name, 0);
    OFFSET(RmMaterialsopticalMaterial, name_len, 8);
    OFFSET(RmMaterialsopticalMaterial, formula, 16);
    OFFSET(RmMaterialsopticalMaterial, coefficients, 24);
    OFFSET(RmMaterialsopticalMaterial, coefficients_len, 32);
    OFFSET(RmMaterialsopticalMaterial, range_um, 40);
    OFFSET(RmMaterialsopticalMaterial, references, 56);
    OFFSET(RmMaterialsopticalMaterial, references_len, 64);
    CHECK(sizeof(RmMaterialsopticalOptionalMaterial) == 80);
    OFFSET(RmMaterialsopticalOptionalMaterial, value, 0);
    OFFSET(RmMaterialsopticalOptionalMaterial, present, 72);
}

/* Given either C float type, exercise the same layouts and boundary checks. */
#define TYPED_TESTS(T, S) \
static void CALL(layouts, S)(Checks *state) \
{ \
    CHECK(sizeof(TYPE(Complex, S)) == 2 * sizeof(T)); \
    OFFSET(TYPE(Complex, S), re, 0); \
    OFFSET(TYPE(Complex, S), im, sizeof(T)); \
    CHECK(sizeof(TYPE(FormulaEntry, S)) == (sizeof(T) == 8 ? 184 : 104)); \
    OFFSET(TYPE(FormulaEntry, S), formula, 0); \
    OFFSET(TYPE(FormulaEntry, S), range_um, sizeof(T)); \
    OFFSET(TYPE(FormulaEntry, S), coefficients, 3 * sizeof(T)); \
    OFFSET(TYPE(FormulaEntry, S), count, 20 * sizeof(T)); \
    OFFSET(TYPE(FormulaEntry, S), references, 20 * sizeof(T) + sizeof(size_t)); \
    OFFSET(TYPE(FormulaEntry, S), references_len, 20 * sizeof(T) + 2 * sizeof(size_t)); \
} \
static void CALL(model_errors, S)(Checks *state) \
{ \
    const T pairs[1][2] = {{0, 0}}; \
    const T four[4] = {0}; \
    const T six[6] = {0}; \
    T out = 17; \
    T triple[3] = {17, 19, 23}; \
    RmMaterialsopticalErrorDetail detail; \
    ERROR(CALL(cauchy, S)(0, 1, pairs, 0, &out, &detail), 257, "lambda", "must be finite and greater than 0"); \
    ERROR(CALL(conrady, S)(0, 1, 0, 0, &out, &detail), 257, "lambda", "must be finite and greater than 0"); \
    ERROR(CALL(herzberger, S)(0, &six, &out, &detail), 257, "lambda", "must be finite and greater than 0"); \
    ERROR(CALL(cauchy_derivatives, S)(0, 1, pairs, 0, &triple, &detail), 257, "lambda", "must be finite and greater than 0"); \
    ERROR(CALL(conrady_derivatives, S)(0, 1, 0, 0, &triple, &detail), 257, "lambda", "must be finite and greater than 0"); \
    ERROR(CALL(herzberger_derivatives, S)(0, &six, &triple, &detail), 257, "lambda", "must be finite and greater than 0"); \
    ERROR(CALL(gas, S)(0, 0, pairs, 0, &out, &detail), 257, "lambda", "must be finite and greater than 0"); \
    ERROR(CALL(retro, S)(0, &four, &out, &detail), 257, "lambda", "must be finite and greater than 0"); \
    ERROR(CALL(exotic, S)(0, &six, &out, &detail), 257, "lambda", "must be finite and greater than 0"); \
    ERROR(CALL(gas_derivatives, S)(0, 0, pairs, 0, &triple, &detail), 257, "lambda", "must be finite and greater than 0"); \
    ERROR(CALL(retro_derivatives, S)(0, &four, &triple, &detail), 257, "lambda", "must be finite and greater than 0"); \
    ERROR(CALL(exotic_derivatives, S)(0, &six, &triple, &detail), 257, "lambda", "must be finite and greater than 0"); \
    CHECK(out == 17 && triple[0] == 17 && triple[1] == 19 && triple[2] == 23); \
} \
static void CALL(polynomial_errors, S)(Checks *state) \
{ \
    const T pairs[1][2] = {{0, 0}}; \
    const T seventeen[17] = {0}; \
    T out = 17; \
    T triple[3] = {17, 19, 23}; \
    RmMaterialsopticalErrorDetail detail; \
    ERROR(CALL(polynomial, S)(0, 1, pairs, 0, &out, &detail), 257, "lambda", "must be finite and greater than 0"); \
    ERROR(CALL(polynomial_derivatives, S)(0, 1, pairs, 0, &triple, &detail), 257, "lambda", "must be finite and greater than 0"); \
    ERROR(CALL(sellmeier, S)(0, 0, pairs, 0, &out, &detail), 257, "lambda", "must be finite and greater than 0"); \
    ERROR(CALL(sellmeier2, S)(0, 0, pairs, 0, &out, &detail), 257, "lambda", "must be finite and greater than 0"); \
    ERROR(CALL(sellmeier_derivatives, S)(0, 0, pairs, 0, &triple, &detail), 257, "lambda", "must be finite and greater than 0"); \
    ERROR(CALL(formula4, S)(0, &seventeen, &out, &detail), 257, "lambda", "must be finite and greater than 0"); \
    ERROR(CALL(formula4_derivatives, S)(0, &seventeen, &triple, &detail), 257, "lambda", "must be finite and greater than 0"); \
    ERROR(CALL(evaluate, S)(1, seventeen, 1, 0, &out, &detail), 1025, "lambda", "must be finite and greater than 0"); \
    CHECK(out == 17 && triple[0] == 17 && triple[1] == 19 && triple[2] == 23); \
    ERROR(CALL(cauchy, S)(1, 1, pairs, 0, NULL, &detail), 1283, "out", "the pointer is null"); \
    CHECK(out == 17); \
    CHECK(CALL(cauchy, S)(0, 1, pairs, 0, &out, NULL) == 257); \
    CHECK(out == 17); \
    ERROR(CALL(sellmeier, S)(1, -1, pairs, 0, &out, &detail), 2, "", "n^2 is not greater than 0: no real refractive index"); \
    CHECK(out == 17); \
} \
static void CALL(optical_errors, S)(Checks *state) \
{ \
    T out = 17; \
    TYPE(Complex, S) z = {17, 19}; \
    const TYPE(Complex, S) bad = {(T)NAN, 0}; \
    RmMaterialsopticalErrorDetail detail; \
    ERROR(CALL(group_index, S)(0, 1, 0, &out, &detail), 257, "lambda", "must be finite and greater than 0"); \
    ERROR(CALL(group_velocity_dispersion, S)(0, 0, &out, &detail), 257, "lambda", "must be finite and greater than 0"); \
    ERROR(CALL(dispersion_parameter, S)(0, 0, &out, &detail), 257, "lambda", "must be finite and greater than 0"); \
    ERROR(CALL(abbe_number, S)((T)NAN, 2, 1, &out, &detail), 257, "n_d", "must be finite and greater than 0"); \
    ERROR(CALL(nk_from_permittivity, S)(bad, &z, &detail), 257, "eps", "must be finite"); \
    ERROR(CALL(permittivity_from_nk, S)(-1, 0, &z, &detail), 257, "n", "must be finite and not negative"); \
    ERROR(CALL(absorption_coefficient, S)(-1, 1, &out, &detail), 257, "k", "must be finite and not negative"); \
    ERROR(CALL(extinction_coefficient, S)(-1, 1, &out, &detail), 257, "alpha", "must be finite and not negative"); \
    ERROR(CALL(photon_energy_ev, S)(0, &out, &detail), 257, "lambda_um", "must be finite and greater than 0"); \
    ERROR(CALL(wavelength_um, S)(0, &out, &detail), 257, "energy_ev", "must be finite and greater than 0"); \
    ERROR(CALL(wavenumber_per_cm, S)(0, &out, &detail), 257, "lambda_um", "must be finite and greater than 0"); \
    ERROR(CALL(wavelength_from_wavenumber_um, S)(0, &out, &detail), 257, "wavenumber_per_cm", "must be finite and greater than 0"); \
    ERROR(CALL(frequency_thz, S)(0, &out, &detail), 257, "lambda_um", "must be finite and greater than 0"); \
    ERROR(CALL(wavelength_from_frequency_um, S)(0, &out, &detail), 257, "frequency_thz", "must be finite and greater than 0"); \
    CHECK(out == 17 && z.re == 17 && z.im == 19); \
} \
static void CALL(other_errors, S)(Checks *state) \
{ \
    const T pairs[1][2] = {{0, 0}}; \
    const T triples[1][3] = {{1, 1, 0}}; \
    const T quads[1][4] = {{0, 0, 0, 0}}; \
    TYPE(Complex, S) z = {17, 19}; \
    T out = 17; \
    TYPE(FormulaEntry, S) entry; \
    const uint8_t invalid[] = {255}; \
    T buffer[1][3] = {{17, 19, 23}}; \
    size_t written = 29; \
    RmMaterialsopticalErrorDetail detail; \
    ERROR(CALL(drude, S)(0, 1, 0, 0, &z, &detail), 257, "omega", "must be finite and greater than 0"); \
    ERROR(CALL(lorentz, S)(0, 1, triples, 0, &z, &detail), 257, "omega", "must be finite and greater than 0"); \
    ERROR(CALL(drude_lorentz, S)(0, 1, 0, 0, triples, 0, &z, &detail), 257, "omega", "must be finite and greater than 0"); \
    ERROR(CALL(brendel_bormann, S)(0, 1, 0, 0, quads, 0, &z, &detail), 257, "omega", "must be finite and greater than 0"); \
    ERROR(CALL(tauc_lorentz, S)(0, 1, 1, 2, 1, 1, &z, &detail), 257, "energy", "must be finite and greater than 0"); \
    ERROR(CALL(interpolate_nk, S)(0, triples, 1, &z, &detail), 257, "lambda", "must be finite and greater than 0"); \
    ERROR(CALL(kk_eps1, S)(0, 1, pairs, 1, &out, &detail), 257, "energy", "must be finite and greater than 0"); \
    memset(&entry, 0xa5, sizeof entry); \
    ERROR(CALL(parse_formula, S)(invalid, 1, &entry, &detail), 257, "text", "must be valid UTF-8"); \
    CHECK(bytes_equal(&entry, sizeof entry, 0xa5)); \
    ERROR(CALL(parse_tabulated, S)(invalid, 1, buffer, 1, &written, &detail), 257, "text", "must be valid UTF-8"); \
    CHECK(written == 29 && buffer[0][0] == 17 && buffer[0][1] == 19 && buffer[0][2] == 23); \
    CHECK(out == 17 && z.re == 17 && z.im == 19); \
} \
static void CALL(exact_values, S)(Checks *state) \
{ \
    const T pairs[1][2] = {{0, 0}}; \
    const T triples[1][3] = {{0, 0, 0}}; \
    const T coefficients[1] = {(T)1.25}; \
    T out = 0; \
    TYPE(Complex, S) z = {0, 0}; \
    const TYPE(Complex, S) eps = {(T)2.25, 0}; \
    RmMaterialsopticalErrorDetail detail; \
    /* Exact representable cases from tests/fixtures/values{,_f32}.tsv. */ \
    CHECK(CALL(cauchy, S)((T)0.5, 1, pairs, 0, &out, NULL) == 0); \
    CHECK(out == 1); \
    CHECK(CALL(group_index, S)(1, 2, 1, &out, NULL) == 0); \
    CHECK(out == 1); \
    CHECK(CALL(nk_from_permittivity, S)(eps, &z, NULL) == 0); \
    CHECK(z.re == (T)1.5 && z.im == 0); \
    CHECK(CALL(permittivity_from_nk, S)(3, 3, &z, NULL) == 0); \
    CHECK(z.re == 0 && z.im == 18); \
    CHECK(CALL(drude, S)(1, 1, 0, 0, &z, NULL) == 0); \
    CHECK(z.re == 1 && z.im == 0); \
    CHECK(CALL(lorentz, S)(1, (T)2.25, triples, 0, &z, NULL) == 0); \
    CHECK(z.re == (T)2.25 && z.im == 0); \
    ERROR(CALL(evaluate, S)(1, coefficients, 1, (T)0.6, &out, &detail), 0, "", ""); \
    CHECK(out == (T)1.5); \
} \
static void CALL(loader_values, S)(Checks *state) \
{ \
    /* Synthetic grammar cases use test numbers, with no material data. */ \
    const uint8_t formula[] = "REFERENCES: test\nDATA:\n  - type: formula 5\n    wavelength_range: 1 2\n    coefficients: 1\n"; \
    const uint8_t table[] = "DATA:\n  - type: tabulated nk\n    data: |\n      1 2 0\n      2 3 0\n"; \
    TYPE(FormulaEntry, S) entry; \
    T buffer[2][3] = {{0}}; \
    size_t written = 29; \
    RmMaterialsopticalErrorDetail detail; \
    ERROR(CALL(parse_formula, S)(formula, sizeof formula - 1, &entry, &detail), 0, "", ""); \
    CHECK(entry.formula == 5 && entry.count == 1); \
    CHECK(entry.range_um[0] == 1 && entry.range_um[1] == 2); \
    CHECK(entry.coefficients[0] == 1 && entry.coefficients[16] == 0); \
    CHECK(entry.references == formula + 12 && entry.references_len == 4); \
    CHECK(memcmp(entry.references, "test", 4) == 0); \
    ERROR(CALL(parse_tabulated, S)(table, sizeof table - 1, NULL, 2, &written, &detail), 771, "out", "the pointer is null"); \
    CHECK(written == 29); \
    ERROR(CALL(parse_tabulated, S)(table, sizeof table - 1, buffer, 2, &written, &detail), 0, "", ""); \
    CHECK(written == 2); \
    CHECK(buffer[0][0] == 1 && buffer[0][1] == 2 && buffer[0][2] == 0); \
    CHECK(buffer[1][0] == 2 && buffer[1][1] == 3 && buffer[1][2] == 0); \
} \
static void CALL(material_checks, S)(Checks *state) \
{ \
    RmMaterialsopticalOptionalMaterial material = {0}; \
    RmMaterialsopticalErrorDetail detail; \
    T out = 17; \
    CHECK(CALL(material, S)(0, &material, NULL) == 0); \
    CHECK(material.present == 1); \
    CHECK(CALL(find, S)(material.value.name, material.value.name_len, &material, NULL) == 0); \
    CHECK(material.present == 1); \
    ERROR(CALL(refractive_index, S)(&material.value, -1, &out, &detail), 513, "lambda_um", "must be inside the material wavelength range"); \
    CHECK(out == 17); \
    ERROR(CALL(material, S)(0, NULL, &detail), 515, "out", "the pointer is null"); \
    CHECK(material.present == 1); \
    CHECK(CALL(material, S)(SIZE_MAX, &material, NULL) == 0); \
    CHECK(material.present == 0 && material.value.name == NULL && material.value.coefficients == NULL); \
    CHECK(CALL(find, S)((const uint8_t *)"absent", 6, &material, NULL) == 0); \
    CHECK(material.present == 0); \
}

TYPED_TESTS(double, )
TYPED_TESTS(float, _f32)

static void fixed_functions(Checks *state)
{
    const char *const names[] = {"ok", "invalid_input", "no_value", "null_pointer", "panic", "unknown_error"};
    for (int32_t kind = 0; kind < 6; kind++) {
        CHECK(rm_materialsoptical_error_kind(kind + 768) == kind);
        CHECK(strcmp(rm_materialsoptical_error_kind_name(kind + 768), names[kind]) == 0);
    }
    CHECK(strcmp(rm_materialsoptical_error_kind_name(255), "unknown") == 0);
    CHECK(strcmp(rm_materialsoptical_version(), "0.1.0") == 0);
}

int main(void)
{
    Checks state = {0, 0};
    fixed_layouts(&state);
    rm_materialsoptical_layouts(&state);
    rm_materialsoptical_layouts_f32(&state);
    rm_materialsoptical_model_errors(&state);
    rm_materialsoptical_model_errors_f32(&state);
    rm_materialsoptical_polynomial_errors(&state);
    rm_materialsoptical_polynomial_errors_f32(&state);
    rm_materialsoptical_optical_errors(&state);
    rm_materialsoptical_optical_errors_f32(&state);
    rm_materialsoptical_other_errors(&state);
    rm_materialsoptical_other_errors_f32(&state);
    rm_materialsoptical_exact_values(&state);
    rm_materialsoptical_exact_values_f32(&state);
    rm_materialsoptical_loader_values(&state);
    rm_materialsoptical_loader_values_f32(&state);
    rm_materialsoptical_material_checks(&state);
    rm_materialsoptical_material_checks_f32(&state);
    fixed_functions(&state);
    printf("%u checks\n", state.checks);
    return state.failed;
}
