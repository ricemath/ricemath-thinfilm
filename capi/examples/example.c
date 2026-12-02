/* C99 example: lengths in nanometres, angles in radians. */
#include "ricemath_thinfilm.h"
#include <stdio.h>

int main(void) {
    const rm_thinfilm_complex air = {1.0, 0.0};
    const rm_thinfilm_complex glass = {1.5, 0.0};
    const rm_thinfilm_layer film = {{1.38, 0.0}, 99.6};
    const rm_thinfilm_layer layers[2] = {{{2.4, 0.0}, 57.3}, {{1.38, 0.0}, 99.6}};
    const rm_thinfilm_complex_f32 glass32 = {1.5f, 0.0f};
    const rm_thinfilm_layer_f32 film32 = {{1.38f, 0.0f}, 99.6f};
    rm_thinfilm_complex z;
    rm_thinfilm_error_detail detail;
    double out;
    float out32;
    int32_t code;
    if (rm_thinfilm_interface_reflectance(RM_THINFILM_POLARIZATION_S,
            &air, &glass, 0.0, &out, NULL) != RM_THINFILM_OK) { return 1; }
    (void)printf("interface S: %.17g\n", out);
    if (rm_thinfilm_film_reflectance(RM_THINFILM_POLARIZATION_S,
            1.0, &film, &glass, 550.0, 0.3, &out, NULL) != RM_THINFILM_OK) { return 1; }
    (void)printf("film S: %.17g\n", out);
    if (rm_thinfilm_film_reflectance(RM_THINFILM_POLARIZATION_P,
            1.0, &film, &glass, 550.0, 0.3, &out, NULL) != RM_THINFILM_OK) { return 1; }
    (void)printf("film P: %.17g\n", out);
    if (rm_thinfilm_stack_reflection(RM_THINFILM_POLARIZATION_S,
            1.0, layers, 2, &glass, 550.0, 0.0, &z, NULL) != RM_THINFILM_OK) { return 1; }
    (void)printf("stack S: %.17g %.17g\n", z.re, z.im);
    if (rm_thinfilm_brewster_angle(1.0, 1.5, &out, NULL) != RM_THINFILM_OK) { return 1; }
    (void)printf("Brewster: %.17g\n", out);
    if (rm_thinfilm_film_reflectance_f32(RM_THINFILM_POLARIZATION_S,
            1.0f, &film32, &glass32, 550.0f, 0.3f, &out32, NULL) != RM_THINFILM_OK) { return 1; }
    (void)printf("film S f32: %.9g\n", (double)out32);
    code = rm_thinfilm_critical_angle(1.0, 1.5, &out, &detail);
    (void)printf("critical: %d %d %d %s: %s\n", (int)code,
        (int)rm_thinfilm_error_kind(code), (int)(code >> 8),
        rm_thinfilm_error_kind_name(code), detail.reason);
    return 0;
}
