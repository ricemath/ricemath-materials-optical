#include "ricemath_materialsoptical.h"
#include <inttypes.h>
#include <stdio.h>
#include <stdlib.h>

int main(void)
{
    /* Test coefficients, not a material fit; wavelengths in micrometres. */
    const double terms[1][2] = {{1.25, 1.0}};
    RmMaterialsopticalErrorDetail detail;
    RmMaterialsopticalComplex eps;
    double value;
    float energy;
    int32_t code;

    if (rm_materialsoptical_sellmeier(2.0, 0.0, terms, 1, &value, &detail)) {
        return EXIT_FAILURE;
    }
    printf("Sellmeier n=%.15g\n", value);
    if (rm_materialsoptical_conrady(2.0, 1.5, 0.25, 0.0, &value, NULL)) {
        return EXIT_FAILURE;
    }
    printf("Conrady n=%.15g\n", value);
    if (rm_materialsoptical_drude(1.0, 1.0, 2.0, 1.0, &eps, NULL)) {
        return EXIT_FAILURE;
    }
    printf("Drude eps=%.15g + i %.15g\n", eps.re, eps.im);
    if (rm_materialsoptical_group_index(2.0, 1.5, -0.1, &value, NULL)) {
        return EXIT_FAILURE;
    }
    printf("Group index=%.15g\n", value);
    if (rm_materialsoptical_photon_energy_ev_f32(2.0F, &energy, NULL)) {
        return EXIT_FAILURE;
    }
    printf("Photon energy f32=%.6g eV\n", (double)energy);
    code = rm_materialsoptical_photon_energy_ev(0.0, &value, &detail);
    if (code == RM_MATERIALSOPTICAL_OK) {
        return EXIT_FAILURE;
    }
    printf("Failure code=%" PRId32 " kind=%" PRId32 " name=%s position=%" PRId32
           " field=%s reason=%s\n", code, rm_materialsoptical_error_kind(code),
           rm_materialsoptical_error_kind_name(code), code / 256 - 1,
           detail.field, detail.reason);
    return EXIT_SUCCESS;
}
