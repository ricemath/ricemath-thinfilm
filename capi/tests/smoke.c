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
#define SCALAR(S, name, ...) (v = nan_value, \
    CHECK(FN(name, S)(__VA_ARGS__, &v, NULL) == 0), CHECK(isfinite(v)))
#define COMPLEX(S, name, ...) (z.re = nan_value, z.im = nan_value, \
    CHECK(FN(name, S)(__VA_ARGS__, &z, NULL) == 0), \
    CHECK(isfinite(z.re)), CHECK(isfinite(z.im)))
/* One body expands into the same checks for double and float. */
#define PRECISION(TEST, T, S, C, L, EPS, TOL) \
static void TEST(void) { \
    const C air = {(T)1, (T)0}; const C glass = {(T)1.5, (T)0}; const C bad = {(T)0, (T)0}; \
    const L film = {{(T)1.38, (T)0}, (T)99.6}; \
    const L layers[2] = {{{(T)2.4, (T)0}, (T)57.3}, {{(T)1.38, (T)0}, (T)99.6}}; \
    const L slab = {{(T)1.5, (T)0}, (T)1000}; \
    const T samples[3] = {(T)0.2, (T)0.5, (T)0.8}; \
    const T white[3] = {(T)95, (T)100, (T)108}; \
    const T nan_value = (T)NAN; \
    T v = (T)42; T reference; T out[3] = {(T)NAN, (T)NAN, (T)NAN}; \
    C z = air; C rs; C rp; \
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
    CHECK(FN(tir_phase_shifts, S)((T)1.5, (T)1, (T)0.8, out, NULL) == 0); \
    CHECK(isfinite(out[0]) && isfinite(out[1])); \
    SCALAR(S, tir_phase_difference, (T)1.5, (T)1, (T)0.8); \
    SCALAR(S, penetration_depth, (T)1.5, (T)1, (T)0.8, (T)550); \
    CHECK(FN(xyz_from_cielab, S)(samples, white, out, NULL) == 0); \
    CHECK(isfinite(out[0]) && isfinite(out[1]) && isfinite(out[2])); \
    CHECK(FN(cielch, S)(white, out, NULL) == 0); \
    CHECK(isfinite(out[0]) && isfinite(out[1]) && isfinite(out[2])); \
    SCALAR(S, delta_e76, white, samples); SCALAR(S, delta_e2000, white, samples); \
    COMPLEX(S, rough_reflection, 0, &air, &glass, (T)0, (T)550, (T)2); \
    COMPLEX(S, debye_waller_reflection, 0, &air, &glass, (T)0, (T)550, (T)2); \
    COMPLEX(S, rough_transmission, 0, &air, &glass, (T)0, (T)550, (T)2); \
    SCALAR(S, rough_interface_reflectance, 0, &air, &glass, (T)0, (T)550, (T)2); \
    COMPLEX(S, film_phase_thickness, (T)1, &film, (T)550, (T)0.3); \
    SCALAR(S, film_extremum_wavelength, (T)1, (T)1.38, (T)99.6, (T)0, (T)1); \
    SCALAR(S, film_thickness_from_fringes, (T)1, (T)1.38, (T)0, (T)500, (T)600); \
    CHECK(FN(delta_e76, S)(white, white, &v, NULL) == 0 && v == (T)0); \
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
/* Extra exports are checked separately to keep each smoke function small. */
#define EXTRA_PRECISION(TEST, T, S, C, L) \
static void TEST(void) { \
    const C glass = {(T)1.5, (T)0}; \
    const L layers[2] = {{{(T)2.4, (T)0}, (T)57.3}, {{(T)1.38, (T)0}, (T)99.6}}; \
    const L slab = {{(T)1.5, (T)0}, (T)1000}; \
    const T nan_value = (T)NAN; \
    T v; T out[3]; C z; \
    SCALAR(S, ideal_ar_index, (T)1, (T)2.25); CHECK(fabs((double)v - 1.5) <= 1e-5); \
    SCALAR(S, quarter_wave_ar_reflectance, (T)1, (T)1.38, (T)1.5); \
    CHECK(FN(v_coat_thicknesses, S)((T)1, (T)2.2, (T)1.38, (T)4, (T)550, out, NULL) == 0); \
    CHECK(isfinite(out[0]) && isfinite(out[1])); \
    COMPLEX(S, rho_from_angles, (T)0.5, (T)1); \
    CHECK(FN(ellipsometric_nsc, S)((T)0.5, (T)1, out, NULL) == 0); \
    CHECK(isfinite(out[0]) && isfinite(out[1]) && isfinite(out[2])); \
    COMPLEX(S, pseudo_dielectric_from_angles, (T)0.5, (T)1, (T)1, (T)1); \
    SCALAR(S, incoherent_stack_reflectance, 0, (T)1, &slab, 1, (T)1, (T)550, (T)0.3); \
    SCALAR(S, incoherent_stack_transmittance, 0, (T)1, &slab, 1, (T)1, (T)550, (T)0.3); \
    SCALAR(S, incoherent_stack_absorptance, 0, (T)1, &slab, 1, (T)1, (T)550, (T)0.3); \
    SCALAR(S, stack_layer_absorptance, 0, (T)1, layers, 2, &glass, (T)550, (T)0.3, 1); \
    SCALAR(S, stack_flux_at, 0, (T)1, layers, 2, &glass, (T)550, (T)0.3, 1, (T)10); \
    SCALAR(S, stack_absorption_density, 0, (T)1, layers, 2, &glass, (T)550, (T)0.3, 1, (T)10); \
    CHECK(FN(stack_layer_absorptances, S)(0, (T)1, layers, 2, &glass, (T)550, (T)0.3, out, NULL) == 0); \
    CHECK(isfinite(out[0]) && isfinite(out[1])); \
    CHECK(FN(stack_ellipsometric_angles, S)((T)1, layers, 2, &glass, (T)550, (T)0.3, out, NULL) == 0); \
    CHECK(isfinite(out[0]) && isfinite(out[1])); \
}
EXTRA_PRECISION(test_extra_double, double, , rm_thinfilm_complex, rm_thinfilm_layer)
EXTRA_PRECISION(test_extra_float, float, _f32, rm_thinfilm_complex_f32, rm_thinfilm_layer_f32)
static int all_zero(const rm_thinfilm_error_detail *d) {
    const unsigned char *b = (const unsigned char *)d; size_t i;
    for (i = 0; i < sizeof(*d); ++i) { if (b[i] != 0) { return 0; } }
    return 1;
}
static void test_detail(void) {
    rm_thinfilm_error_detail d; double out = 42; rm_thinfilm_complex z; float f = 1.0f;
    const rm_thinfilm_complex air = {1, 0}; const rm_thinfilm_complex bad = {0, 0};
    static const rm_thinfilm_layer many[65] = {{{1.5, 0}, 100.0}};
    const rm_thinfilm_layer_f32 film = {{1.38f, 0.0f}, 99.6f}; const rm_thinfilm_complex_f32 glass = {1.5f, 0.0f};
    CHECK(sizeof(d) == 208); CHECK(offsetof(rm_thinfilm_error_detail, code) == 0);
    CHECK(offsetof(rm_thinfilm_error_detail, set) == 4); CHECK(offsetof(rm_thinfilm_error_detail, expected) == 8);
    CHECK(offsetof(rm_thinfilm_error_detail, found) == 16); CHECK(offsetof(rm_thinfilm_error_detail, index) == 24);
    CHECK(offsetof(rm_thinfilm_error_detail, expected_value) == 32); CHECK(offsetof(rm_thinfilm_error_detail, found_value) == 40);
    CHECK(offsetof(rm_thinfilm_error_detail, field) == 48); CHECK(offsetof(rm_thinfilm_error_detail, reason) == 80);
    CHECK(RM_THINFILM_DETAIL_EXPECTED == 1U && RM_THINFILM_DETAIL_FOUND == 2U && RM_THINFILM_DETAIL_INDEX == 4U);
    CHECK(RM_THINFILM_DETAIL_EXPECTED_VALUE == 8U && RM_THINFILM_DETAIL_FOUND_VALUE == 16U);
    (void)memset(&d, 0x5a, sizeof(d));
    CHECK(rm_thinfilm_critical_angle(1.0, 1.5, &out, &d) == 2); CHECK(d.code == 2); CHECK(d.field[0] == 0);
    CHECK(strcmp(d.reason, "no total internal reflection") == 0); CHECK(d.set == 0);
    CHECK(rm_thinfilm_fresnel_reflection(0, &bad, &air, 0.0, &z, &d) == 513);
    CHECK(strcmp(d.field, "incident") == 0); CHECK(strcmp(d.reason, "must be greater than 0") == 0);
    CHECK(rm_thinfilm_stack_reflectance(0, 1.0, many, 65, &air, 550.0, 0.0, &out, &d) == 1025);
    CHECK(strcmp(d.field, "layers_len") == 0); CHECK(d.set == 3U); CHECK(d.expected == 64U); CHECK(d.found == 65U);
    CHECK(rm_thinfilm_brewster_angle(1.0, 1.5, NULL, &d) == 771); CHECK(strcmp(d.field, "out") == 0);
    CHECK(strcmp(d.reason, "the pointer is null") == 0);
    CHECK(rm_thinfilm_brewster_angle(1.0, 1.5, &out, &d) == 0); CHECK(all_zero(&d));
    CHECK(rm_thinfilm_film_reflectance_f32(0, 1.0f, &film, &glass, 550.0f, 2.0f, &f, &d) == 1537);
    CHECK(strcmp(d.field, "angle") == 0);
}

int main(void) {
    static const char *const names[] = {"ok", "invalid_input", "no_value", "null_pointer", "panic", "unknown_error"};
    int32_t i;
    test_double(); test_float(); test_extra_double(); test_extra_float(); test_detail();
    CHECK(rm_thinfilm_error_kind(513) == 1);
    CHECK(strcmp(rm_thinfilm_error_kind_name(513), "invalid_input") == 0);
    for (i = 0; i < 6; ++i) { CHECK(strcmp(rm_thinfilm_error_kind_name(i), names[i]) == 0); }
    CHECK(strcmp(rm_thinfilm_error_kind_name(99), "unknown") == 0);
    CHECK(strlen(rm_thinfilm_version()) > 0);
    (void)printf("%u checks\n", checks);
    return failures;
}
