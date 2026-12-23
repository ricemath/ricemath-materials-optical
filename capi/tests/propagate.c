/* C99 test of the _propagate exports: reference values, optional pointers, atomic errors and
 * four concurrent callers whose results must equal their serial results. */
#include "ricemath_materials_optical_uncertain.h"
#include <math.h>
#include <pthread.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>

#define CALLERS 4
#define REPEATS 200

typedef struct {
    int32_t code;
    double value[2];
    double std_dev[2];
    int32_t note[2];
    double grad[4];
    char field[32];
} Result;

/* Case 0: valid; case 1: near_limit warning; case 2: negative std_dev (error). */
static Result run_case(int which, double scale)
{
    Result r;
    RmMaterialsopticalErrorDetail detail;
    const double v[2] = {0.1 * scale, 0.8 * scale};
    double u[2] = {0.001 * scale, 0.002 * scale};
    const double corr[4] = {1.0, 0.25, 0.25, 1.0};
    memset(&r, 0, sizeof r);
    memset(&detail, 0, sizeof detail);
    if (which == 1) {
        u[1] = 0.4 * scale; /* the two-sigma interval of lambda reaches zero */
    }
    if (which == 2) {
        u[0] = -1.0;
    }
    r.code = rm_materials_optical_absorption_coefficient_propagate(
        v, u, corr, r.value, r.std_dev, r.note, r.grad, &detail);
    memcpy(r.field, detail.field, sizeof r.field);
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
    int i;
    if (a->code != b->code || strcmp(a->field, b->field) != 0) {
        return 0;
    }
    for (i = 0; i < 2; i++) {
        if (!same_bits(a->value[i], b->value[i]) || !same_bits(a->std_dev[i], b->std_dev[i]) ||
            a->note[i] != b->note[i]) {
            return 0;
        }
    }
    for (i = 0; i < 4; i++) {
        if (!same_bits(a->grad[i], b->grad[i])) {
            return 0;
        }
    }
    return 1;
}

static Result serial[CALLERS][3];

static void *worker(void *arg)
{
    int *index = arg;
    int id = *index;
    int i;
    int which;
    for (i = 0; i < REPEATS; i++) {
        for (which = 0; which < 3; which++) {
            Result r = run_case(which, 1.0 + (double)id);
            if (!same(&r, &serial[id][which])) {
                *index = -1; /* report the mismatch to main through the slot */
            }
        }
    }
    return NULL;
}

/* Runs the four callers and returns 0 when each matches its serial results. */
static int run_threads(void)
{
    pthread_t threads[CALLERS];
    int ids[CALLERS] = {0, 1, 2, 3};
    int id;
    int which;
    int failed = 0;
    for (id = 0; id < CALLERS; id++) {
        for (which = 0; which < 3; which++) {
            serial[id][which] = run_case(which, 1.0 + (double)id);
        }
    }
    for (id = 0; id < CALLERS; id++) {
        if (pthread_create(&threads[id], NULL, worker, &ids[id]) != 0) {
            return 1;
        }
    }
    for (id = 0; id < CALLERS; id++) {
        pthread_join(threads[id], NULL);
        failed |= ids[id] < 0;
    }
    return failed;
}

int main(void)
{
    Result first = run_case(0, 1.0);
    Result warn = run_case(1, 1.0);
    Result bad = run_case(2, 1.0);
    double lambda_sd;
    double expected;
    int32_t code;
    const double v[1] = {0.8};
    const double u[1] = {0.0};
    double value[1] = {-777.0};
    double sd[1] = {-777.0};
    int32_t note[1] = {-777};

    if (first.code != 0 || first.note[0] != 0) {
        puts("FAIL: valid call");
        return 1;
    }
    /* variance = sum g_i g_j u_i u_j r_ij for g = (4 pi / lambda, -4 pi k / lambda^2). */
    lambda_sd = 0.002;
    expected = pow(4.0 * 3.14159265358979323846 / 0.8 * 0.001, 2) +
               pow(4.0 * 3.14159265358979323846 * 0.1 / 0.64 * lambda_sd, 2) -
               2.0 * 0.25 * (4.0 * 3.14159265358979323846 / 0.8 * 0.001) *
                   (4.0 * 3.14159265358979323846 * 0.1 / 0.64 * lambda_sd);
    if (fabs(first.std_dev[0] * first.std_dev[0] - expected) > 1e-12 * expected) {
        puts("FAIL: correlated variance");
        return 1;
    }
    if (warn.code != 0 || warn.note[0] != (RM_MATERIALS_OPTICAL_NOTE_NEAR_LIMIT + 256 * 2)) {
        puts("FAIL: near_limit note");
        return 1;
    }
    if (bad.code != 1 + 256 * 2 || strcmp(bad.field, "std_dev") != 0 || bad.value[0] != 0.0) {
        puts("FAIL: std_dev error");
        return 1;
    }
    code = rm_materials_optical_photon_energy_ev_propagate(v, u, NULL, value, sd, note, NULL, NULL);
    if (code != 0 || value[0] == -777.0 || sd[0] != 0.0 || note[0] != 0) {
        puts("FAIL: optional pointers");
        return 1;
    }
    code = rm_materials_optical_photon_energy_ev_propagate(v, u, NULL, NULL, sd, note, NULL, NULL);
    if ((code & 255) != 3 || sd[0] != 0.0) {
        puts("FAIL: required pointer");
        return 1;
    }
    if (run_threads() != 0) {
        puts("FAIL: concurrent callers differ from serial results");
        return 1;
    }
    puts("propagate: ok");
    return 0;
}
