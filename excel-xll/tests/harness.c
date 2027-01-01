#include <windows.h> // IWYU pragma: keep
#include <minwindef.h>
#include <winnt.h>
#include <stringapiset.h>
#include <winnls.h>
#include <libloaderapi.h>
/* Given the XLL, verify registration and bitwise C API parity under wine. */
#include "xll_abi.h"
#include "ricemath_thinfilm.h"
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <stdint.h>
#include <stddef.h>

int replay(HMODULE module, const char *path);
int replay_edges(void);
int result_matches(const XLOPER12 *value, int32_t code, const double *reference, size_t count);
const XLOPER12 *invoke(HMODULE module, const char *name, const double *args, size_t length, int *registered);

static int failures;
static unsigned int frees;
static unsigned int coercions;
static unsigned int array_frees;
#define SHAPE(name, id, help, type, args, params, body, wire) {"xll_" #name, "THINFILM." #id, type, help, 0},
static struct Expected { const char *procedure; const char *name; const char *type; const char *help; unsigned int seen; } expected[] = {
#define UDF(name, id, shape, help) shape(name, id, help)
#include "udf_list.h"
#undef UDF
#define UDFU(name, id, type, args, help, enc, nargs, nin, nout) {"xll_" #name "_u", "THINFILM." #id "_U", type, help, 0},
#include "udf_u_list.h"
#undef UDFU
};
#undef SHAPE
static void check(int condition, const char *message) {
    if (condition == 0) { fprintf(stderr, "FAIL: %s\n", message); ++failures; }
}
static int same_string(const XLOPER12 *operand, const char *text) {
    size_t length = strlen(text);
    if (operand == NULL || operand->xltype != xltypeStr || operand->val.str == NULL || length > 255) { return 0; }
    if (operand->val.str[0] != length) { return 0; }
    for (size_t i = 0; i < length; ++i) {
        if (operand->val.str[i + 1] != (XCHAR)(unsigned char)text[i]) { return 0; }
    }
    return 1;
}
__declspec(dllexport) int WINAPI MdCallBack12(int function, int count, XLOPER12 **args, XLOPER12 *out);
__declspec(dllexport) int WINAPI MdCallBack12(int function, int count, XLOPER12 **args, XLOPER12 *out) {
    static XCHAR module[] = {8, 't', 'e', 's', 't', '.', 'x', 'l', 'l'};
    if (function == xlGetName && count == 0 && out != NULL) {
        out->xltype = xltypeStr; out->val.str = module; return xlretSuccess;
    }
    if (function == xlFree && count == 1 && args != NULL) {
        if (args[0]->xltype == xltypeStr) { check(same_string(args[0], "test.xll"), "free module name"); ++frees; } else { ++array_frees; } return xlretSuccess;
    }
    if (function == xlCoerce && count >= 1 && args != NULL && out != NULL && args[0] != NULL) {
        *out = *args[0]; out->xltype |= xlbitXLFree; ++coercions; return xlretSuccess;
    }
    if (function != xlfRegister || count < 11 || count > 40 || args == NULL || out == NULL) {
        check(0, "unexpected callback or arity"); return 1;
    }
    check(same_string(args[0], "test.xll"), "registration module");
    for (size_t i = 0; i < sizeof(expected) / sizeof(expected[0]); ++i) {
        struct Expected *row = &expected[i];
        if (!same_string(args[1], row->procedure)) { continue; }
        ++row->seen;
        check(same_string(args[2], row->type), "thread safe type text");
        check(same_string(args[3], row->name), "Excel name");
        check(same_string(args[6], "ricemath thinfilm"), "category");
        check(same_string(args[9], row->help), "function help");
        check(args[5] != NULL && args[5]->xltype == xltypeNum && args[5]->val.num == 1.0, "worksheet registration");
        check(count == (int)strlen(row->type) + 8, "argument help count");
        for (int j = 10; j < count; ++j) { check(args[j] != NULL && args[j]->xltype == xltypeStr && args[j]->val.str[0] != 0, "argument help"); }
        out->xltype = xltypeNum; out->val.num = (double)(i + 1); return xlretSuccess;
    }
    check(0, "unknown registration"); return 1;
}
static int same_bits(double left, double right) {
    uint64_t a = 0;
    uint64_t b = 0;
    memcpy(&a, &left, sizeof(a)); memcpy(&b, &right, sizeof(b)); return a == b;
}
int result_matches(const XLOPER12 *value, int32_t code, const double *reference, size_t count) {
    if (value == NULL) { return 0; }
    if (code != 0) { int32_t kind = rm_thinfilm_error_kind(code); return value->xltype == xltypeErr && value->val.err == ((kind == 1 || kind == 2) ? xlerrNum : xlerrValue); }
    if (count == 1) { return value->xltype == xltypeNum && same_bits(value->val.num, reference[0]); }
    if (value->xltype != xltypeMulti || value->val.array.rows != 1 || value->val.array.columns != (int32_t)count || value->val.array.lparray == NULL) { return 0; }
    for (size_t i = 0; i < count; ++i) { if (value->val.array.lparray[i].xltype != xltypeNum || !same_bits(value->val.array.lparray[i].val.num, reference[i])) { return 0; } }
    return 1;
}
struct Wire { const double *args; size_t length; size_t cursor; size_t used; size_t last; XLOPER12 operands[8]; XLOPER12 cells[1024]; size_t cells_used; int bad; };
static double take_scalar(struct Wire *wire) {
    if (wire->cursor >= wire->length) { wire->bad = 1; return 0; }
    return wire->args[wire->cursor++];
}
static XLOPER12 *take_vector(struct Wire *wire, size_t count, int layers) {
    if (layers != 0) { double n = take_scalar(wire); if (!(n >= 0 && n <= 1024 && (double)(size_t)n == n)) { wire->bad = 1; return NULL; } count = (size_t)n * (layers > 0 ? 3U : 1U); }
    wire->last = count;
    if (wire->used >= 8 || count > 1024 - wire->cells_used || count > wire->length - wire->cursor) { wire->bad = 1; return NULL; }
    XLOPER12 *operand = &wire->operands[wire->used++];
    operand->xltype = xltypeMulti; operand->val.array.rows = 1; operand->val.array.columns = (int32_t)count; operand->val.array.lparray = &wire->cells[wire->cells_used];
    for (size_t i = 0; i < count; ++i) { wire->cells[wire->cells_used].xltype = xltypeNum; wire->cells[wire->cells_used++].val.num = take_scalar(wire); }
    return operand;
}
#define EXPAND(...) __VA_ARGS__
#define SHAPE(function_name, id, help, type, argnames, params, body, inputs) \
static const XLOPER12 *call_##function_name(HMODULE module, const double *args, size_t length) { \
    typedef XLOPER12 *(WINAPI *Function)(EXPAND params); Function function = NULL; \
    FARPROC address = GetProcAddress(module, "xll_" #function_name); memcpy((void *)&function, (const void *)&address, sizeof(function)); \
    check(function != NULL, "missing rm_thinfilm_" #function_name); if (function == NULL) { return NULL; } \
    struct Wire wire = {.args = args, .length = length}; EXPAND inputs }
#define UDF(name, id, shape, help) shape(name, id, help)
#include "udf_list.h"
#undef UDF
#undef SHAPE
const XLOPER12 *invoke(HMODULE module, const char *name, const double *args, size_t length, int *registered) {
    static const struct Call { const char *name; const XLOPER12 *(*function)(HMODULE, const double *, size_t); } calls[] = {
#define UDF(name, id, shape, help) {#name, call_##name},
#include "udf_list.h"
#undef UDF
    };
    for (size_t i = 0; i < sizeof(calls) / sizeof(calls[0]); ++i) { if (strcmp(name, calls[i].name) == 0) { *registered = 1; return calls[i].function(module, args, length); } }
    return NULL;
}
#include "udf_u_calls.h"
/* Given the reference table, every _U function must give the std_dev of the table. */
static size_t split_numbers(char *text, double *out, size_t capacity) {
    size_t count = 0;
    for (const char *part = strtok(text, ";"); part != NULL && count < capacity; part = strtok(NULL, ";")) { out[count++] = strtod(part, NULL); }
    return count;
}
struct UArgs { XLOPER12 operands[32]; XLOPER12 cells[64]; size_t used; size_t cell_used; const XLOPER12 *list[32]; size_t count; };
static void u_scalar(struct UArgs *a, double value) {
    XLOPER12 *operand = &a->operands[a->used++];
    operand->xltype = xltypeNum; operand->val.num = value; a->list[a->count++] = operand;
}
static void u_range(struct UArgs *a, const double *values, size_t width) {
    XLOPER12 *operand = &a->operands[a->used++];
    operand->xltype = xltypeMulti; operand->val.array.rows = 1; operand->val.array.columns = (int32_t)width;
    operand->val.array.lparray = &a->cells[a->cell_used];
    for (size_t i = 0; i < width; ++i) { a->cells[a->cell_used].xltype = xltypeNum; a->cells[a->cell_used++].val.num = values[i]; }
    a->list[a->count++] = operand;
}
static size_t u_width(char kind) {
    if (kind == 's') { return 1; }
    return kind == 'c' ? 2U : 3U;
}
static void u_build(const struct UCall *entry, char polarization, const double *values, const double *devs, const XLOPER12 **args) {
    struct UArgs plain = {0};
    struct UArgs spread = {0};
    size_t at = 0;
    for (const char *kind = entry->enc; *kind != '\0'; ++kind) {
        if (*kind == 'p') { u_scalar(&plain, polarization == 'S' ? 0.0 : 1.0); continue; }
        if (*kind == 'n' || *kind == 'o') { u_scalar(&plain, 4.0); continue; }
        size_t width = u_width(*kind);
        if (width == 1) { u_scalar(&plain, values[at]); u_scalar(&spread, devs[at]); }
        else { u_range(&plain, &values[at], width); u_range(&spread, &devs[at], width); }
        at += width;
    }
    for (size_t i = 0; i < plain.count; ++i) { args[i] = plain.list[i]; }
    for (size_t i = 0; i < spread.count; ++i) { args[plain.count + i] = spread.list[i]; }
}
static int u_close(double got, double want) {
    double diff = got - want;
    if (diff < 0) { diff = -diff; }
    double scale = want < 0 ? -want : want;
    if (scale < 1e-20) { scale = 1e-20; }
    return diff <= 1e-9 * scale;
}
static int u_row(HMODULE module, char *line, size_t *seen) {
    const char *field[8] = {0};
    size_t found = 0;
    for (const char *part = strtok(line, "\t\r\n"); part != NULL && found < 8; part = strtok(NULL, "\t\r\n")) { field[found++] = part; }
    if (found != 8 || strtod(field[5], NULL) != 0.0) { return 0; }
    const struct UCall *entry = NULL;
    for (size_t i = 0; i < sizeof(ucalls) / sizeof(ucalls[0]); ++i) { if (strcmp(ucalls[i].name, field[0]) == 0) { entry = &ucalls[i]; } }
    if (entry == NULL) { return 0; }
    char numbers[2][1024] = {{0}, {0}};
    (void)strncpy(numbers[0], field[3], sizeof(numbers[0]) - 1U);
    (void)strncpy(numbers[1], field[4], sizeof(numbers[1]) - 1U);
    double values[32] = {0};
    double devs[32] = {0};
    if (split_numbers(numbers[0], values, 32) != entry->n_in || split_numbers(numbers[1], devs, 32) != entry->n_in) { fprintf(stderr, "reference row width: %s\n", entry->name); return 1; }
    const XLOPER12 *args[32] = {0};
    u_build(entry, field[2][0], values, devs, args);
    const XLOPER12 *got = entry->function(module, args);
    unsigned int component = (unsigned int)strtoul(field[1], NULL, 10);
    ++*seen;
    if (got == NULL || got->xltype != xltypeMulti || got->val.array.rows != (int32_t)entry->n_out || got->val.array.columns != 3 || component >= entry->n_out) { fprintf(stderr, "reference shape: %s\n", entry->name); return 1; }
    const XLOPER12 *row = &got->val.array.lparray[(size_t)component * 3U];
    if (row[1].xltype != xltypeNum || row[2].xltype != xltypeStr || !u_close(row[1].val.num, strtod(field[7], NULL))) { fprintf(stderr, "reference std_dev: %s component %u\n", entry->name, component); return 1; }
    return 0;
}
static int test_uncertain(HMODULE module) {
    FILE *file = fopen("tests/data/uncertain_reference.tsv", "r");
    if (file == NULL) { fprintf(stderr, "FAIL: missing tests/data/uncertain_reference.tsv\n"); return 1; }
    char line[8192];
    size_t seen = 0;
    int bad = 0;
    while (fgets(line, (int)sizeof(line), file) != NULL) {
        if (line[0] != '#' && line[0] != '\n' && line[0] != '\0') { bad += u_row(module, line, &seen); }
    }
    (void)fclose(file);
    if (seen < 50) { fprintf(stderr, "FAIL: only %u reference rows replayed\n", (unsigned int)seen); ++bad; }
    /* A blank standard deviation counts as 0; a negative one is #NUM!. */
    struct UArgs blank = {0};
    u_scalar(&blank, 1.0); u_scalar(&blank, 1.5);
    blank.operands[blank.used].xltype = xltypeNil; blank.list[blank.count++] = &blank.operands[blank.used++];
    blank.operands[blank.used].xltype = xltypeMissing; blank.list[blank.count++] = &blank.operands[blank.used++];
    const XLOPER12 *answer = call_brewster_angle_u(module, blank.list);
    if (answer == NULL || answer->xltype != xltypeMulti || answer->val.array.lparray[1].val.num != 0.0) { fprintf(stderr, "FAIL: blank std_dev\n"); ++bad; }
    struct UArgs negative = {0};
    u_scalar(&negative, 1.0); u_scalar(&negative, 1.5); u_scalar(&negative, -0.1); u_scalar(&negative, 0.0);
    answer = call_brewster_angle_u(module, negative.list);
    if (answer == NULL || answer->xltype != xltypeErr || answer->val.err != xlerrNum) { fprintf(stderr, "FAIL: negative std_dev\n"); ++bad; }
    struct UArgs edge = {0};
    u_scalar(&edge, 0.001); u_scalar(&edge, 1.5); u_scalar(&edge, 0.001); u_scalar(&edge, 0.0);
    answer = call_brewster_angle_u(module, edge.list);
    if (answer == NULL || answer->xltype != xltypeMulti || answer->val.array.lparray[2].val.str[0] == 0) { fprintf(stderr, "FAIL: near_limit note\n"); ++bad; }
    return bad;
}
#include "docs_checks.h"

static int in_scope(const char *name) {
    size_t length = strlen(name);
    if (length >= 4 && strcmp(name + length - 4, "_f32") == 0) { return 0; }
    /* The forms of this language come with its own task. */
    if (length >= 6 && strcmp(name + length - 6, "_ratio") == 0) { return 0; }
    if (length >= 4 && strcmp(name + length - 4, "_i64") == 0) { return 0; }
    if (strcmp(name, "error_kind") == 0 || strcmp(name, "error_kind_name") == 0 || strcmp(name, "version") == 0) { return 0; }
    return strstr(name, "callback") == NULL;
}
static int row_present(const char *name) {
    for (size_t i = 0; i < sizeof(expected) / sizeof(expected[0]); ++i) {
        if (strcmp(expected[i].procedure + 4, name) == 0) { return 1; }
    }
    return 0;
}
static void scan_header_line(char *line) {
    char *cursor = line;
    while ((cursor = strstr(cursor, "rm_thinfilm_")) != NULL) {
        cursor += 12;
        char *end = cursor;
        while ((*end >= '0' && *end <= '9') || (*end >= 'a' && *end <= 'z') || *end == '_') { ++end; }
        if (*end != '(') { cursor = end; continue; }
        *end = '\0';
        if (in_scope(cursor) != 0 && row_present(cursor) == 0) {
            fprintf(stderr, "missing UDF row: rm_thinfilm_%s\n", cursor);
            ++failures;
        }
        cursor = end + 1;
    }
}
/* Every f64 optical export in the C header has one registration row. */
static void require_rows(void) {
    const char *path = "capi/include/ricemath_thinfilm.h";
    FILE *file = fopen(path, "r");
    if (file == NULL) { fprintf(stderr, "FAIL: missing header %s\n", path); ++failures; return; }
    char line[8192];
    while (fgets(line, (int)sizeof(line), file) != NULL) { scan_header_line(line); }
    if (ferror(file) != 0) { fprintf(stderr, "FAIL: read header %s\n", path); ++failures; }
    (void)fclose(file);
}
static void test_edges(HMODULE module) {
    const double invalid_pairs[][5] = {{2, 1.5, -1, 1, 1.5}, {2, 1.5, 0.5, 1, 1.5}, {2, 1.5, 1e30, 1, 1.5}};
    for (size_t i = 0; i < 3; ++i) { check(result_matches(call_bragg_reflectance(module, invalid_pairs[i], 5), 1, NULL, 0), "checked pair count"); }
    const double invalid_polarization[] = {0.5, 1.5, 0, 1, 0, 0.2};
    check(result_matches(call_fresnel_reflection(module, invalid_polarization, 6), 1, NULL, 0), "checked polarization");
    failures += replay_edges();
    check(array_frees == coercions && coercions != 0, "free every coerced array exactly once");
}
int main(int argc, char **argv) {
    check(argc >= 2, "XLL path argument");
    if (argc < 2) { return 1; }
    WCHAR path[32768];
    if (MultiByteToWideChar(CP_UTF8, MB_ERR_INVALID_CHARS, argv[1], -1, path, 32768) == 0) { return 1; }
    HMODULE module = LoadLibraryW(path);
    check(module != NULL, "load XLL"); if (module == NULL) { return 1; }
    typedef int (WINAPI *Lifecycle)(void);
    Lifecycle open = NULL;
    Lifecycle close = NULL;
    FARPROC address = GetProcAddress(module, "xlAutoOpen"); memcpy((void *)&open, (const void *)&address, sizeof(open));
    address = GetProcAddress(module, "xlAutoClose"); memcpy((void *)&close, (const void *)&address, sizeof(close));
    check(open != NULL && close != NULL, "lifecycle exports");
    if (open != NULL) { check(open() == 1, "xlAutoOpen"); }
    for (size_t i = 0; i < sizeof(expected) / sizeof(expected[0]); ++i) { check(expected[i].seen == 1, "registered exactly once"); }
    check(frees == 1, "module name freed once");
    require_rows();
    failures += test_uncertain(module);
    failures += docs_check(module);
    check(argc >= 3, "results path argument");
    if (argc >= 3) { failures += replay(module, argv[2]); }
    test_edges(module);
    typedef XLOPER12 *(WINAPI *Manager)(const XLOPER12 *);
    Manager manager = NULL;
    address = GetProcAddress(module, "xlAddInManagerInfo12"); memcpy((void *)&manager, (const void *)&address, sizeof(manager));
    check(manager != NULL, "manager export");
    if (manager != NULL) {
        XLOPER12 action = {.val.num = 1.0, .xltype = xltypeNum};
        check(same_string(manager(&action), "ricemath thinfilm"), "manager name");
        const XLOPER12 *invalid = manager(NULL);
        check(invalid != NULL && invalid->xltype == xltypeErr && invalid->val.err == xlerrValue, "manager invalid action");
    }
    if (close != NULL) { check(close() == 1, "xlAutoClose"); }
    check(FreeLibrary(module) != 0, "unload XLL");
    printf("XLL: %u registrations, scalar/pair bits and errors; %d failures\n", (unsigned int)(sizeof(expected) / sizeof(expected[0])), failures);
    return failures == 0 ? 0 : 1;
}
