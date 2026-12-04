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
    if (function != xlfRegister || count < 11 || count > 18 || args == NULL || out == NULL) {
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
/* The gate compiles this translation unit, including its document checks. */
#define XLL_DOCUMENT_TESTS "docs.c"
#include XLL_DOCUMENT_TESTS
#undef XLL_DOCUMENT_TESTS

static int in_scope(const char *name) {
    size_t length = strlen(name);
    if (length >= 4 && strcmp(name + length - 4, "_f32") == 0) { return 0; }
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
