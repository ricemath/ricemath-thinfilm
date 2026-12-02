/* C99 ABI and numerical smoke checks for both floating-point precisions. */
#include "ricemath_thinfilm.h"
#include <float.h>
#include <math.h>
#include <stdio.h>
#include <string.h>
#include <stddef.h>
#include <stdint.h>

static int failures = 0;
static unsigned int checks = 0;
static void check(int condition, const char *name) {
    ++checks;
    if (!condition) { (void)printf("FAIL: %s\n", name); failures = 1; }
}
#define CHECK(x) check((x), #x)
#define FN_(name, suffix) rm_thinfilm_##name##suffix
#define FN(name, suffix) FN_(name, suffix)
#define SCALAR(S, name, ...) do { \
    v = nan_value; CHECK(FN(name, S)(__VA_ARGS__, &v, NULL) == 0); CHECK(isfinite(v)); \
} while (0)
#define COMPLEX(S, name, ...) do { \
    z.re = nan_value; z.im = nan_value; \
    CHECK(FN(name, S)(__VA_ARGS__, &z, NULL) == 0); \
    CHECK(isfinite(z.re) && isfinite(z.im)); \
} while (0)
/* One body expands into the same checks for double and float. */
#define PRECISION(TEST, T, S, C, L, EPS, TOL) \
static void TEST(void) { \
    const C air = {(T)1, (T)0}, glass = {(T)1.5, (T)0}, bad = {(T)0, (T)0}; \
    const L film = {{(T)1.38, (T)0}, (T)99.6}; \
    const L layers[2] = {{{(T)2.4, (T)0}, (T)57.3}, {{(T)1.38, (T)0}, (T)99.6}}; \
    const L slab = {{(T)1.5, (T)0}, (T)1000}; \
    const T samples[3] = {(T)0.2, (T)0.5, (T)0.8}; \
    const T white[3] = {(T)95, (T)100, (T)108}; \
    const T nan_value = (T)NAN; \
    T v = (T)42, reference, out[3] = {(T)NAN, (T)NAN, (T)NAN}; \
    C z = air, rs, rp; \
    CHECK(sizeof(C) == 2 * sizeof(T)); CHECK(offsetof(C, re) == 0); \
    CHECK(offsetof(C, im) == sizeof(T)); CHECK(sizeof(L) == 3 * sizeof(T)); \
    CHECK(offsetof(L, index) == 0); CHECK(offsetof(L, thickness) == 2 * sizeof(T)); \
    COMPLEX(S, normal_index, &glass, (T)0.5); \
    COMPLEX(S, fresnel_reflection, 0, &air, &glass, (T)0); rs = z; \
    COMPLEX(S, fresnel_reflection, 1, &air, &glass, (T)0); rp = z; \
    CHECK(rp.re == -rs.re && rp.im == -rs.im); \
    COMPLEX(S, fresnel_transmission, 0, &air, &glass, (T)0.5); \
    SCALAR(S, interface_reflectance, 0, &air, &glass, (T)0); reference = v; \
    SCALAR(S, interface_transmittance, 0, &air, &glass, (T)0.5); \
    SCALAR(S, brewster_angle, (T)1, (T)1.5); SCALAR(S, critical_angle, (T)1.5, (T)1); \
    SCALAR(S, refraction_angle, (T)1, (T)1.5, (T)0.5); \
    COMPLEX(S, film_reflection, 0, (T)1, &film, &glass, (T)550, (T)0.3); \
    COMPLEX(S, film_transmission, 0, (T)1, &film, &glass, (T)550, (T)0.3); \
    SCALAR(S, film_reflectance, 0, (T)1, &film, &glass, (T)550, (T)0.3); \
    SCALAR(S, film_transmittance, 0, (T)1, &film, &glass, (T)550, (T)0.3); \
    COMPLEX(S, stack_reflection, 0, (T)1, layers, 2, &glass, (T)550, (T)0.3); \
    COMPLEX(S, stack_transmission, 0, (T)1, layers, 2, &glass, (T)550, (T)0.3); \
    SCALAR(S, stack_reflectance, 0, (T)1, layers, 0, &glass, (T)550, (T)0); \
    CHECK(fabs((double)v - (double)reference) <= 4 * (double)(EPS) * fabs((double)reference)); \
    SCALAR(S, stack_transmittance, 0, (T)1, layers, 2, &glass, (T)550, (T)0.3); \
    SCALAR(S, stack_absorptance, 0, (T)1, layers, 2, &glass, (T)550, (T)0.3); \
    CHECK(fabs((double)v) <= (TOL)); \
    SCALAR(S, internal_transmittance, &slab, (T)0.3, (T)550); \
    SCALAR(S, cascade_reflectance, (T)0.04, (T)0.96, (T)0.04, (T)0.96, (T)0.04, (T)0.9); \
    SCALAR(S, cascade_transmittance, (T)0.96, (T)0.04, (T)0.04, (T)0.96, (T)0.8); \
    SCALAR(S, slab_reflectance, 0, (T)1, &slab, (T)1, (T)550, (T)0.3); \
    SCALAR(S, slab_transmittance, 0, (T)1, &slab, (T)1, (T)550, (T)0.3); \
    COMPLEX(S, fresnel_reflection, 0, &air, &glass, (T)0.5); rs = z; \
    COMPLEX(S, fresnel_reflection, 1, &air, &glass, (T)0.5); rp = z; \
    COMPLEX(S, pseudo_dielectric, &rp, &rs, (T)1, (T)0.3); \
    CHECK(FN(ellipsometric_angles, S)(&rp, &rs, out, NULL) == 0); \
    CHECK(isfinite(out[0]) && isfinite(out[1])); \
    CHECK(FN(tristimulus, S)(samples, samples, samples, samples, 3, out, NULL) == 0); \
    CHECK(isfinite(out[0]) && isfinite(out[1]) && isfinite(out[2])); \
    CHECK(FN(chromaticity, S)(white, out, NULL) == 0); \
    CHECK(isfinite(out[0]) && isfinite(out[1])); \
    CHECK(FN(cielab, S)(white, white, out, NULL) == 0); \
    CHECK(isfinite(out[0]) && isfinite(out[1]) && isfinite(out[2])); \
    SCALAR(S, quarter_wave_thickness, (T)1.38, (T)550, (T)0); \
    CHECK(fabs((double)v - 550 / (4 * 1.38)) <= (TOL) * (550 / (4 * 1.38))); \
    SCALAR(S, bragg_reflectance, (T)2.4, (T)1.38, 5, (T)1, (T)1.5); \
    SCALAR(S, bragg_bandwidth, (T)2.4, (T)1.38); \
    v = (T)42; CHECK(FN(critical_angle, S)((T)1, (T)1.5, &v, NULL) == 2); \
    CHECK(v == (T)42); \
    CHECK(FN(fresnel_reflection, S)(0, &bad, &glass, (T)0, &z, NULL) == 513); \
    CHECK(FN(fresnel_reflection, S)(2, &air, &glass, (T)0, &z, NULL) == 257); \
    CHECK(FN(brewster_angle, S)((T)1, (T)1.5, NULL, NULL) == 771); \
    CHECK(FN(stack_reflectance, S)(0, (T)1, layers, 65, &glass, (T)550, (T)0, &v, NULL) == 1025); \
}
PRECISION(test_double, double, , rm_thinfilm_complex, rm_thinfilm_layer, DBL_EPSILON, 1e-12)
PRECISION(test_float, float, _f32, rm_thinfilm_complex_f32, rm_thinfilm_layer_f32, FLT_EPSILON, 1e-5)

int main(void) {
    static const char *const names[] = {"ok", "invalid_input", "no_value", "null_pointer", "panic", "unknown_error"};
    int32_t i;
    test_double(); test_float();
    CHECK(rm_thinfilm_error_kind(513) == 1);
    CHECK(strcmp(rm_thinfilm_error_kind_name(513), "invalid_input") == 0);
    for (i = 0; i < 6; ++i) { CHECK(strcmp(rm_thinfilm_error_kind_name(i), names[i]) == 0); }
    CHECK(strcmp(rm_thinfilm_error_kind_name(99), "unknown") == 0);
    CHECK(strlen(rm_thinfilm_version()) > 0);
    (void)printf("%u checks\n", checks);
    return failures;
}
