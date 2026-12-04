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

static int failures;
static unsigned int frees;
#define TYPE_TWO "QBB$"
#define TYPE_THREE "QBBB$"
#define TYPE_PAIR "QBBB$"
static struct Expected { const char *procedure; const char *name; const char *type; const char *help; unsigned int seen; } expected[] = {
#define UDF(name, id, shape, help) {"xll_" #name, "THINFILM." #id, TYPE_##shape, help, 0},
#include "udf_list.h"
#undef UDF
};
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
__declspec(dllexport) int WINAPI MdCallBack12(int function, int count, XLOPER12 **args, XLOPER12 *out); // NOLINT(readability-identifier-naming): Host callback ABI.
__declspec(dllexport) int WINAPI MdCallBack12(int function, int count, XLOPER12 **args, XLOPER12 *out) { // NOLINT(readability-identifier-naming): Host callback ABI.
    static XCHAR module[] = {8, 't', 'e', 's', 't', '.', 'x', 'l', 'l'};
    if (function == xlGetName && count == 0 && out != NULL) {
        out->xltype = xltypeStr; out->val.str = module; return xlretSuccess;
    }
    if (function == xlFree && count == 1 && args != NULL) {
        check(same_string(args[0], "test.xll"), "free module name"); ++frees; return xlretSuccess;
    }
    if (function == xlCoerce && count >= 1 && args != NULL && out != NULL && args[0] != NULL) {
        *out = *args[0]; return xlretSuccess;
    }
    if (function != xlfRegister || count < 12 || count > 13 || args == NULL || out == NULL) {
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
        check(count == (strlen(row->type) == 4 ? 12 : 13), "argument help count");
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
static void verify(const XLOPER12 *value, int32_t code, const double *reference, int count) {
    check(value != NULL, "non-null result");
    if (value == NULL) { return; }
    if (code != RM_THINFILM_OK) {
        check(value->xltype == xltypeErr && value->val.err == xlerrNum, "invalid input / no value maps to NUM"); return;
    }
    if (count == 1) {
        check(value->xltype == xltypeNum && same_bits(value->val.num, reference[0]), "scalar C bits"); return;
    }
    check(value->xltype == xltypeMulti && value->val.array.rows == 1 && value->val.array.columns == count && value->val.array.lparray != NULL, "one-row pair without free flag");
    if (value->xltype != xltypeMulti || value->val.array.lparray == NULL || value->val.array.rows != 1 || value->val.array.columns != count) { return; }
    for (int i = 0; i < count; ++i) {
        check(value->val.array.lparray[i].xltype == xltypeNum && same_bits(value->val.array.lparray[i].val.num, reference[i]), "pair C bits");
    }
}
#define TWO(name) static void test_##name(HMODULE module) { \
    typedef XLOPER12 *(WINAPI *Function)(double, double); Function function = NULL; \
    FARPROC udf_address = GetProcAddress(module, "xll_" #name); memcpy((void *)&function, (const void *)&udf_address, sizeof(function)); \
    check(function != NULL, "export " #name); if (function == NULL) { return; } \
    const double inputs[][2] = {{1.5, 1.0}, {-1.0, 1.0}, {1.0, 1.5}, {1.0, 0.0}}; \
    for (size_t n = 0; n < sizeof(inputs) / sizeof(inputs[0]); ++n) { double reference = 0; \
        int32_t code = rm_thinfilm_##name(inputs[n][0], inputs[n][1], &reference, NULL); \
        verify(function(inputs[n][0], inputs[n][1]), code, &reference, 1); } \
}
#define THREE_TEST(name, size) static void test_##name(HMODULE module) { \
    typedef XLOPER12 *(WINAPI *Function)(double, double, double); Function function = NULL; \
    FARPROC udf_address = GetProcAddress(module, "xll_" #name); memcpy((void *)&function, (const void *)&udf_address, sizeof(function)); \
    check(function != NULL, "export " #name); if (function == NULL) { return; } \
    const double inputs[][3] = {{1.5, 1.0, 0.3}, {1.5, 1.0, 1.0}, {-1.0, 1.0, 1.0}, {1.5, 1.0, -1.0}}; \
    for (size_t n = 0; n < sizeof(inputs) / sizeof(inputs[0]); ++n) { double reference[size] = {0}; \
        int32_t code = rm_thinfilm_##name(inputs[n][0], inputs[n][1], inputs[n][2], reference, NULL); \
        verify(function(inputs[n][0], inputs[n][1], inputs[n][2]), code, reference, size); } \
}
#define THREE(name) THREE_TEST(name, 1)
#define PAIR(name) THREE_TEST(name, 2)
#define UDF(name, id, shape, help) shape(name)
#include "udf_list.h"
#undef UDF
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
#define UDF(name, id, shape, help) test_##name(module);
#include "udf_list.h"
#undef UDF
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
