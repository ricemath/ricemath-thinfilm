/* Given the guide, require every registered id and the exported UDF example. */
/* Included by harness.c so the gate's existing harness command checks the guide. */
#include <windows.h> // IWYU pragma: keep
#include <minwindef.h>
#include "xll_abi.h"
#include <stdio.h>
#include <string.h>
#include <stddef.h>

static int docs_line(FILE *file, char *line, size_t capacity) {
    if (fgets(line, (int)capacity, file) == NULL) { return 0; }
    line[strcspn(line, "\r\n")] = '\0';
    return 1;
}
static int docs_expect(FILE *file, const char *wanted, size_t number) {
    char line[8192] = {0};
    int present = docs_line(file, line, sizeof(line));
    if (present != 0 && strcmp(line, wanted) == 0) { return 0; }
    fprintf(stderr, "XLL document line %u: expected [%s], found [%s]\n",
            (unsigned int)number, wanted, present != 0 ? line : "<end of file>");
    return 1;
}
static int docs_names(FILE *file) {
    static const char *const names[] = {
#define UDF(name, id, shape, help) "| `THINFILM." #id "` |",
#include "udf_list.h"
#undef UDF
    };
    unsigned int seen[sizeof(names) / sizeof(names[0])] = {0};
    char line[8192] = {0};
    while (docs_line(file, line, sizeof(line)) != 0) {
        for (size_t i = 0; i < sizeof(names) / sizeof(names[0]); ++i) {
            if (strncmp(line, names[i], strlen(names[i])) == 0) { ++seen[i]; }
        }
    }
    for (size_t i = 0; i < sizeof(names) / sizeof(names[0]); ++i) {
        if (seen[i] != 1) {
            fprintf(stderr, "XLL document: expected one function table row %s, found %u\n", names[i], seen[i]);
            return 1;
        }
    }
    return ferror(file) != 0 ? 1 : 0;
}
static int docs_example(HMODULE module, FILE *file) {
    static const struct Example {
        const char *name;
        const char *formula;
        double args[3];
        size_t count;
        int error;
    } examples[] = {
        {"brewster_angle", "=THINFILM.BREWSTER_ANGLE(1,1.5)", {1, 1.5}, 2, 0},
        {"quarter_wave_thickness", "=THINFILM.QUARTER_WAVE_THICKNESS(1.38,550,0)", {1.38, 550, 0}, 3, 0},
        {"chromaticity", "=THINFILM.CHROMATICITY({20,30,50})", {20, 30, 50}, 3, 0},
        {"brewster_angle", "=THINFILM.BREWSTER_ANGLE(-1,1.5)", {-1, 1.5}, 2, 1}
    };
    char line[8192] = {0};
    const char *marker = "<!-- expected output of the XLL harness example -->";
    while (docs_line(file, line, sizeof(line)) != 0 && strcmp(line, marker) != 0) {}
    if (strcmp(line, marker) != 0) { fprintf(stderr, "XLL document: missing example marker\n"); return 1; }
    if (docs_expect(file, "```text", 0) != 0) { return 1; }
    for (size_t i = 0; i < sizeof(examples) / sizeof(examples[0]); ++i) {
        const struct Example *example = &examples[i];
        int registered = 0;
        const XLOPER12 *value = invoke(module, example->name, example->args, example->count, &registered);
        char output[512];
        if (registered == 0 || value == NULL) { return 1; }
        if (example->error != 0 && value->xltype == xltypeErr && value->val.err == xlerrNum) {
            (void)snprintf(output, sizeof(output), "%s | #NUM!", example->formula);
        } else if (example->error == 0 && value->xltype == xltypeNum) {
            (void)snprintf(output, sizeof(output), "%s | %.12g", example->formula, value->val.num);
        } else if (example->error == 0 && value->xltype == xltypeMulti &&
                   value->val.array.rows == 1 && value->val.array.columns == 2 &&
                   value->val.array.lparray != NULL &&
                   value->val.array.lparray[0].xltype == xltypeNum && value->val.array.lparray[1].xltype == xltypeNum) {
            (void)snprintf(output, sizeof(output), "%s | %.12g, %.12g", example->formula,
                           value->val.array.lparray[0].val.num, value->val.array.lparray[1].val.num);
        } else { fprintf(stderr, "XLL document: unexpected result for %s\n", example->formula); return 1; }
        puts(output);
        if (docs_expect(file, output, i + 1) != 0) { return 1; }
    }
    return docs_expect(file, "```", 5);
}
static int docs_check(HMODULE module) {
    FILE *file = fopen("docs/excel-xll.md", "r");
    if (file == NULL) { fprintf(stderr, "XLL document: missing docs/excel-xll.md\n"); return 1; }
    int faults = docs_names(file);
    if (fseek(file, 0, SEEK_SET) != 0) { ++faults; }
    else { faults += docs_example(module, file); }
    if (fclose(file) != 0) { ++faults; }
    return faults;
}
