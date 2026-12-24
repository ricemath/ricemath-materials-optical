/* C99 test of the measured exports: every function links in both precisions, a call returns its
 * measured result, and four concurrent callers obtain their serial results, error details and
 * static note text. */
#include "ricemath_materials_optical_uncertain.h"
#include <math.h>
#include <pthread.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>

#define CALLERS 4
#define REPEATS 200

typedef void (*Any)(void);
#define ANY(f) ((Any)(f))

static const Any exports[] = {
    ANY(rm_materials_optical_absorption_coefficient_u), ANY(rm_materials_optical_absorption_coefficient_f32_u),
    ANY(rm_materials_optical_extinction_coefficient_u), ANY(rm_materials_optical_extinction_coefficient_f32_u),
    ANY(rm_materials_optical_photon_energy_ev_u), ANY(rm_materials_optical_photon_energy_ev_f32_u),
    ANY(rm_materials_optical_wavelength_um_u), ANY(rm_materials_optical_wavelength_um_f32_u),
    ANY(rm_materials_optical_wavenumber_per_cm_u), ANY(rm_materials_optical_wavenumber_per_cm_f32_u),
    ANY(rm_materials_optical_wavelength_from_wavenumber_um_u), ANY(rm_materials_optical_wavelength_from_wavenumber_um_f32_u),
    ANY(rm_materials_optical_frequency_thz_u), ANY(rm_materials_optical_frequency_thz_f32_u),
    ANY(rm_materials_optical_wavelength_from_frequency_um_u), ANY(rm_materials_optical_wavelength_from_frequency_um_f32_u),
    ANY(rm_materials_optical_permittivity_from_nk_u), ANY(rm_materials_optical_permittivity_from_nk_f32_u),
    ANY(rm_materials_optical_drude_u), ANY(rm_materials_optical_drude_f32_u),
    ANY(rm_materials_optical_tauc_lorentz_u), ANY(rm_materials_optical_tauc_lorentz_f32_u),
    ANY(rm_materials_optical_conrady_u), ANY(rm_materials_optical_conrady_f32_u),
    ANY(rm_materials_optical_conrady_derivatives_u), ANY(rm_materials_optical_conrady_derivatives_f32_u),
    ANY(rm_materials_optical_group_index_u), ANY(rm_materials_optical_group_index_f32_u),
    ANY(rm_materials_optical_group_velocity_dispersion_u), ANY(rm_materials_optical_group_velocity_dispersion_f32_u),
    ANY(rm_materials_optical_dispersion_parameter_u), ANY(rm_materials_optical_dispersion_parameter_f32_u),
    ANY(rm_materials_optical_abbe_number_u), ANY(rm_materials_optical_abbe_number_f32_u),
    ANY(rm_materials_optical_refractive_index_u), ANY(rm_materials_optical_refractive_index_f32_u),
};

typedef struct {
    int32_t code;
    double value;
    double std_dev;
    int32_t note;
    char field[32];
    char text[96];
} Result;

/* Case 0: valid; case 1: near_limit on the second input; case 2: negative std_dev (error). */
static Result run_case(int which, double scale)
{
    Result r;
    RmMaterialsopticalErrorDetail detail;
    RmMeasured k;
    RmMeasured lambda;
    RmMeasuredOut out;
    memset(&r, 0, sizeof r);
    memset(&detail, 0, sizeof detail);
    k.value = 0.1 * scale;
    k.std_dev = 0.001 * scale;
    lambda.value = 0.8 * scale;
    lambda.std_dev = which == 1 ? 0.4 * scale : 0.002 * scale;
    if (which == 2) {
        k.std_dev = -1.0;
    }
    out.value = -777.0;
    out.std_dev = -777.0;
    out.note = -777;
    r.code = rm_materials_optical_absorption_coefficient_u(k, lambda, &out, &detail);
    r.value = out.value;
    r.std_dev = out.std_dev;
    r.note = out.note;
    memcpy(r.field, detail.field, sizeof r.field);
    if (r.code == 0) {
        strncpy(r.text, rm_materials_optical_note_text(out.note), sizeof r.text - 1);
    }
    return r;
}

static int same_bits(double a, double b)
{
    uint64_t x;
    uint64_t y;
    memcpy(&x, &a, sizeof x);
    memcpy(&y, &b, sizeof y);
    return x == y;
}

static int same(const Result *a, const Result *b)
{
    return a->code == b->code && strcmp(a->field, b->field) == 0 && same_bits(a->value, b->value) &&
           same_bits(a->std_dev, b->std_dev) && a->note == b->note && strcmp(a->text, b->text) == 0;
}

static Result serial[CALLERS][3];
static int failures[CALLERS];

static void *worker(void *arg)
{
    int id = *(int *)arg;
    int i;
    int which;
    for (i = 0; i < REPEATS; i++) {
        for (which = 0; which < 3; which++) {
            Result r = run_case(which, (double)(id + 1));
            if (!same(&r, &serial[id][which])) {
                failures[id]++;
            }
        }
    }
    return NULL;
}

static int exports_present(void)
{
    int i;
    for (i = 0; i < (int)(sizeof exports / sizeof exports[0]); i++) {
        if (exports[i] == NULL) {
            printf("export %d is null\n", i);
            return 0;
        }
    }
    return 1;
}

static int serial_ok(void)
{
    int i;
    int which;
    for (i = 0; i < CALLERS; i++) {
        for (which = 0; which < 3; which++) {
            serial[i][which] = run_case(which, (double)(i + 1));
        }
        if (serial[i][0].code != 0 || serial[i][0].note != 0 ||
            serial[i][1].code != 0 || serial[i][1].note != RM_MATERIALS_OPTICAL_NOTE_NEAR_LIMIT + 256 * 2 ||
            (serial[i][1].text[0] == '\0') || serial[i][2].code == 0 ||
            strcmp(serial[i][2].field, "std_dev") != 0) {
            printf("serial case %d is wrong\n", i);
            return 0;
        }
    }
    return 1;
}

static int threads_ok(void)
{
    pthread_t threads[CALLERS];
    int ids[CALLERS];
    int i;
    for (i = 0; i < CALLERS; i++) {
        ids[i] = i;
        if (pthread_create(&threads[i], NULL, worker, &ids[i]) != 0) {
            printf("thread start failed\n");
            return 0;
        }
    }
    for (i = 0; i < CALLERS; i++) {
        (void)pthread_join(threads[i], NULL);
        if (failures[i] != 0) {
            printf("caller %d saw %d differences\n", i, failures[i]);
            return 0;
        }
    }
    return 1;
}

int main(void)
{
    RmMeasuredOut_f32 single;
    RmMeasuredComplexOut_f32 pair;
    RmMeasuredDerivativesOut threes;
    RmMeasured_f32 one;
    RmMeasured_f32 two;
    RmMeasured a;
    RmMeasured b;
    RmMeasured c;
    RmMeasured d;
    if (!exports_present()) {
        return 1;
    }
    /* Both precisions, one single and one structured output. */
    one.value = 1.0f;
    one.std_dev = 0.01f;
    two.value = 0.1f;
    two.std_dev = 0.0f;
    if (rm_materials_optical_permittivity_from_nk_f32_u(one, two, &pair, NULL) != 0 ||
        pair.re.std_dev <= 0.0f || pair.re.note != 0) {
        printf("permittivity_from_nk_f32_u failed\n");
        return 1;
    }
    if (rm_materials_optical_photon_energy_ev_f32_u(one, &single, NULL) != 0 || single.std_dev <= 0.0f) {
        printf("photon_energy_ev_f32_u failed\n");
        return 1;
    }
    a.value = 1.0;
    a.std_dev = 0.0;
    b.value = 1.5;
    b.std_dev = 0.1;
    c.value = 0.01;
    c.std_dev = 0.0;
    d.value = 0.001;
    d.std_dev = 0.0;
    if (rm_materials_optical_conrady_derivatives_u(a, b, c, d, &threes, NULL) != 0 ||
        threes.n.std_dev <= 0.0 || threes.dn.note != 0) {
        printf("conrady_derivatives_u failed\n");
        return 1;
    }
    if (!serial_ok() || !threads_ok()) {
        return 1;
    }
    return 0;
}
