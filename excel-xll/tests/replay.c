/* Given the native result stream, every registered f64 call must preserve bits. */
#include <stdlib.h>
#include <errno.h>
#include <inttypes.h>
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
    for (char *part = strtok_s(text, ";", &context); part != NULL; part = strtok_s(NULL, ";", &context)) {
        if (*length >= 1024 || strlen(part) != 16) { return 0; }
        char *end = NULL;
        errno = 0;
        uint64_t bits = strtoull(part, &end, 16);
        if (errno != 0 || end == NULL || *end != '\0') { return 0; }
        memcpy(&out[(*length)++], &bits, sizeof(bits));
    }
    return 1;
}
static int replay(HMODULE module, const char *path) {
    FILE *file = fopen(path, "r");
    if (file == NULL) { fprintf(stderr, "missing results file: %s\n", path); return 1; }
    char line[65536];
    unsigned int rows = 0, replayed = 0, skipped = 0, differences = 0, end_count = 0;
    unsigned int valid[58] = {0};
    int ended = 0;
    while (fgets(line, sizeof(line), file) != NULL) {
        if (strncmp(line, "END ", 4) == 0) { if (ended != 0) { ++differences; } ended = 1; end_count = (unsigned int)strtoul(line + 4, NULL, 10); continue; }
        char *fields[8] = {NULL}, *context = NULL;
        size_t columns = 0;
        for (char *p = strtok_s(line, "\t\r\n", &context); p != NULL && columns < 8; p = strtok_s(NULL, "\t\r\n", &context)) { fields[columns++] = p; }
        ++rows;
        if (ended != 0 || columns != 8 || strcmp(fields[0], "R") != 0) { ++differences; continue; }
        if (strcmp(fields[1], "f64") != 0) { ++skipped; continue; }
        unsigned long id = strtoul(fields[2], NULL, 10);
        if (id >= 58) { ++differences; continue; }
        double args[1024] = {0}, want[1024] = {0};
        size_t nargs = 0, nout = 0;
        if (!decode(fields[4], args, &nargs) || !decode(fields[5], want, &nout)) { ++differences; continue; }
        int32_t status = (int32_t)strtol(fields[6], NULL, 10);
        int registered = 0;
        const XLOPER12 *actual = invoke(module, function_names[id], args, nargs, &registered);
        if (registered == 0) { ++skipped; continue; }
        ++replayed;
        int equal = result_matches(actual, status, want, nout);
        if (equal != 0 && status == 0) { ++valid[id]; }
        if (equal == 0 && ++differences <= 10) { fprintf(stderr, "replay difference: %s %s\n", function_names[id], fields[3]); }
    }
    if (ferror(file) != 0 || fclose(file) != 0 || ended == 0 || rows != end_count) { ++differences; }
    for (size_t i = 0; i < 58; ++i) { if (valid[i] == 0) { fprintf(stderr, "no successful replay: rm_thinfilm_%s\n", function_names[i]); ++differences; } }
    printf("XLL replay: %u rows, %u replayed, %u skipped, %u differences\n", rows, replayed, skipped, differences);
    return differences == 0 ? 0 : 1;
}
