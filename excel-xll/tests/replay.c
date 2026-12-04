/* Given the native result stream, every registered f64 call must preserve bits. */
#include <windows.h> // IWYU pragma: keep
#include <minwindef.h>
#include "xll_abi.h"
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <stdint.h>
#include <stddef.h>
#include <errno.h>
#include <limits.h>

int result_matches(const XLOPER12 *value, int32_t code, const double *reference, size_t count);
const XLOPER12 *invoke(HMODULE module, const char *name, const double *args, size_t length, int *registered);
int replay(HMODULE module, const char *path);
int replay_edges(void);

static const char *const function_names[] = {
    "normal_index",
    "fresnel_reflection",
    "fresnel_transmission",
    "interface_reflectance",
    "interface_transmittance",
    "brewster_angle",
    "critical_angle",
    "refraction_angle",
    "film_reflection",
    "film_transmission",
    "film_reflectance",
    "film_transmittance",
    "internal_transmittance",
    "cascade_reflectance",
    "cascade_transmittance",
    "slab_reflectance",
    "slab_transmittance",
    "pseudo_dielectric",
    "quarter_wave_thickness",
    "bragg_reflectance",
    "bragg_bandwidth",
    "ellipsometric_angles",
    "chromaticity",
    "cielab",
    "stack_reflection",
    "stack_transmission",
    "stack_reflectance",
    "stack_transmittance",
    "stack_absorptance",
    "tristimulus",
    "tir_phase_shifts",
    "tir_phase_difference",
    "penetration_depth",
    "xyz_from_cielab",
    "cielch",
    "delta_e76",
    "delta_e2000",
    "stack_ellipsometric_angles",
    "rho_from_angles",
    "ellipsometric_nsc",
    "pseudo_dielectric_from_angles",
    "film_phase_thickness",
    "film_extremum_wavelength",
    "film_thickness_from_fringes",
    "incoherent_stack_reflectance",
    "incoherent_stack_transmittance",
    "incoherent_stack_absorptance",
    "ideal_ar_index",
    "quarter_wave_ar_reflectance",
    "v_coat_thicknesses",
    "stack_layer_absorptance",
    "stack_layer_absorptances",
    "stack_flux_at",
    "stack_absorption_density",
    "rough_reflection",
    "debye_waller_reflection",
    "rough_transmission",
    "rough_interface_reflectance",
};
static int decode(char *text, double *out, size_t *length) {
    *length = 0;
    if (strcmp(text, "-") == 0) { return 1; }
    char *context = NULL;
    for (const char *part = strtok_s(text, ";", &context); part != NULL; part = strtok_s(NULL, ";", &context)) {
        if (*length >= 1024 || strlen(part) != 16) { return 0; }
        char *end = NULL;
        errno = 0;
        uint64_t bits = strtoull(part, &end, 16);
        if (errno != 0 || end == NULL || *end != '\0') { return 0; }
        memcpy(&out[(*length)++], &bits, sizeof(bits));
    }
    return 1;
}
struct Replay { unsigned int rows; unsigned int replayed; unsigned int skipped; unsigned int differences; unsigned int end_count; unsigned int valid[58]; int ended; };
static int split_row(char *line, char *fields[8]) {
    char *context = NULL;
    size_t columns = 0;
    for (char *part = strtok_s(line, "\t\r\n", &context); part != NULL; part = strtok_s(NULL, "\t\r\n", &context)) {
        if (columns == 8) { return 0; }
        fields[columns++] = part;
    }
    return columns == 8 && strcmp(fields[0], "R") == 0;
}
static int unsigned_number(const char *text, unsigned long *value) {
    if (*text < '0' || *text > '9') { return 0; }
    char *end = NULL;
    errno = 0; *value = strtoul(text, &end, 10);
    return errno == 0 && end != NULL && *end == '\0';
}
static void replay_row(HMODULE module, struct Replay *state, char *fields[8]) {
    if (strcmp(fields[1], "f32") == 0) { ++state->skipped; return; }
    unsigned long id = 0;
    unsigned long status = 0;
    if (strcmp(fields[1], "f64") != 0 || !unsigned_number(fields[2], &id) || id >= 58 || !unsigned_number(fields[6], &status) || status > INT32_MAX) { ++state->differences; return; }
    double args[1024] = {0};
    double want[1024] = {0};
    size_t nargs = 0;
    size_t nout = 0;
    if (!decode(fields[4], args, &nargs) || !decode(fields[5], want, &nout)) { ++state->differences; return; }
    int registered = 0;
    const XLOPER12 *actual = invoke(module, function_names[id], args, nargs, &registered);
    if (registered == 0) { ++state->skipped; return; }
    ++state->replayed;
    int equal = result_matches(actual, (int32_t)status, want, nout);
    if (equal != 0 && status == 0) { ++state->valid[id]; }
    if (equal == 0 && ++state->differences <= 10) { fprintf(stderr, "replay difference: %s %s\n", function_names[id], fields[3]); }
}
static void cut_newline(char *line, size_t capacity) {
    for (size_t i = 0; i < capacity; ++i) {
        if (line[i] == '\0') { return; }
        if (line[i] == '\r' || line[i] == '\n') { line[i] = '\0'; return; }
    }
}
static void replay_line(HMODULE module, struct Replay *state, char *line) {
    if (strncmp(line, "END ", 4) == 0) {
        unsigned long count = 0;
        if (state->ended != 0 || !unsigned_number(line + 4, &count)) { ++state->differences; }
        state->ended = 1; state->end_count = (unsigned int)count; return;
    }
    ++state->rows;
    char *fields[8] = {NULL};
    if (state->ended != 0 || !split_row(line, fields)) { ++state->differences; return; }
    replay_row(module, state, fields);
}
int replay_edges(void) {
    int faults = 0;
    char none[] = "-";
    double values[8] = {0};
    size_t length = 1;
    if (decode(none, values, &length) == 0 || length != 0) { fprintf(stderr, "FAIL: dash is no output\n"); ++faults; }
    struct Replay state = {0};
    char malformed[] = "R\tf64\t0";
    replay_line(NULL, &state, malformed);
    if (state.differences != 1) { fprintf(stderr, "FAIL: reject malformed replay row\n"); ++faults; }
    char end[] = "END 1";
    replay_line(NULL, &state, end);
    char duplicate[] = "END 1";
    replay_line(NULL, &state, duplicate);
    if (state.differences != 2) { fprintf(stderr, "FAIL: reject duplicate END\n"); ++faults; }
    return faults;
}
int replay(HMODULE module, const char *path) {
    FILE *file = fopen(path, "r");
    if (file == NULL) { fprintf(stderr, "missing results file: %s\n", path); return 1; }
    struct Replay state = {0};
    char line[65536];
    while (fgets(line, (int)sizeof(line), file) != NULL) { cut_newline(line, sizeof(line)); replay_line(module, &state, line); }
    int read_error = ferror(file);
    int close_error = fclose(file);
    if (read_error != 0 || close_error != 0 || state.ended == 0 || state.rows != state.end_count) { ++state.differences; }
    for (size_t i = 0; i < 58; ++i) { if (state.valid[i] == 0) { fprintf(stderr, "no successful replay: rm_thinfilm_%s\n", function_names[i]); ++state.differences; } }
    printf("XLL replay: %u rows, %u replayed, %u skipped, %u differences\n", state.rows, state.replayed, state.skipped, state.differences);
    return state.differences == 0 ? 0 : 1;
}
