#include <windows.h> // IWYU pragma: keep
#include <minwindef.h>
#include <libloaderapi.h>
#include "xll_abi.h"
#include "ricemath_thinfilm.h"
#include <string.h>
#include <stdint.h>
#include <stddef.h>

static XllCallback callback;
static _Thread_local XLOPER12 result;
static _Thread_local XLOPER12 cells[2];
static XLOPER12 *finish(int32_t code, const double *values, int count) {
    if (code != RM_THINFILM_OK) {
        int32_t kind = rm_thinfilm_error_kind(code);
        result.xltype = xltypeErr;
        result.val.err = (kind == RM_THINFILM_INVALID_INPUT || kind == RM_THINFILM_NO_VALUE) ? xlerrNum : xlerrValue;
    } else if (count == 1) {
        result.xltype = xltypeNum;
        result.val.num = values[0];
    } else {
        for (int i = 0; i < 2; ++i) { cells[i].xltype = xltypeNum; cells[i].val.num = values[i]; }
        result.xltype = xltypeMulti;
        result.val.array.lparray = cells;
        result.val.array.rows = 1;
        result.val.array.columns = 2;
    }
    return &result;
}
#define TWO(name) \
__declspec(dllexport) XLOPER12 *WINAPI xll_##name(double a, double b); \
__declspec(dllexport) XLOPER12 *WINAPI xll_##name(double a, double b) { \
    double values[1] = {0}; \
    int32_t code = rm_thinfilm_##name(a, b, values, NULL); return finish(code, values, 1); }
#define THREE(name) \
__declspec(dllexport) XLOPER12 *WINAPI xll_##name(double a, double b, double c); \
__declspec(dllexport) XLOPER12 *WINAPI xll_##name(double a, double b, double c) { \
    double values[1] = {0}; \
    int32_t code = rm_thinfilm_##name(a, b, c, values, NULL); return finish(code, values, 1); }
#define PAIR(name) \
__declspec(dllexport) XLOPER12 *WINAPI xll_##name(double a, double b, double c); \
__declspec(dllexport) XLOPER12 *WINAPI xll_##name(double a, double b, double c) { \
    double values[2] = {0}; \
    int32_t code = rm_thinfilm_##name(a, b, c, values, NULL); return finish(code, values, 2); }
#define UDF(name, id, shape, help) shape(name)
#include "udf_list.h"
#undef UDF
#define TYPE_TWO "QBB$"
#define TYPE_THREE "QBBB$"
#define TYPE_PAIR "QBBB$"
#define ARGS_TWO "incident,transmitted"
#define ARGS_THREE "incident,transmitted,angle"
#define ARGS_PAIR ARGS_THREE
static const struct Registration { const char *procedure; const char *type; const char *name; const char *arguments; const char *help; } registrations[] = {
#define UDF(name, id, shape, help) {"xll_" #name, TYPE_##shape, "THINFILM." #id, ARGS_##shape, help},
#include "udf_list.h"
#undef UDF
};
/* All registration text is ASCII; Excel strings are length-prefixed UTF-16. */
static void string_operand(XLOPER12 *operand, XCHAR buffer[256], const char *text) {
    size_t length = strlen(text);
    if (length > 255) { length = 255; }
    for (size_t i = 0; i < length; ++i) { buffer[i + 1] = (XCHAR)(unsigned char)text[i]; }
    buffer[0] = (XCHAR)length;
    operand->xltype = xltypeStr;
    operand->val.str = buffer;
}
__declspec(dllexport) int WINAPI xlAutoOpen(void); // NOLINT(readability-identifier-naming): Excel entry point.
__declspec(dllexport) int WINAPI xlAutoOpen(void) { // NOLINT(readability-identifier-naming): Excel entry point.
    FARPROC address = GetProcAddress(GetModuleHandleW(NULL), "MdCallBack12");
    _Static_assert(sizeof(address) == sizeof(callback), "callback pointer size");
    /* Copy the Windows procedure pointer without an incompatible function cast. */
    memcpy((void *)&callback, (const void *)&address, sizeof(callback));
    if (callback == NULL) { return 0; }
    XLOPER12 module = {0};
    if (callback(xlGetName, 0, NULL, &module) != xlretSuccess) { return 0; }
    int success = 1;
    for (size_t i = 0; i < sizeof(registrations) / sizeof(registrations[0]); ++i) {
        const struct Registration *row = &registrations[i];
        const char *texts[] = {row->procedure, row->type, row->name, row->arguments,
            "", "ricemath thinfilm", "", "", row->help,
            "Index of the incident medium, dimensionless, finite and greater than 0.",
            "Index of the transmitted medium, dimensionless, finite and greater than 0.",
            "Angle of incidence from the normal in radians, in [0, pi/2)."};
        XLOPER12 operands[13] = {0};
        XLOPER12 registered = {0};
        XLOPER12 *arguments[13] = {&module};
        XCHAR buffers[12][256] = {{0}};
        int count = row->type[3] == '$' ? 12 : 13;
        for (int j = 1; j < count; ++j) {
            if (j == 5) { operands[j].xltype = xltypeNum; operands[j].val.num = 1; }
            else { string_operand(&operands[j], buffers[j - 1], texts[j - 1]); }
            arguments[j] = &operands[j];
        }
        if (callback(xlfRegister, count, arguments, &registered) != xlretSuccess || registered.xltype != xltypeNum) { success = 0; }
    }
    XLOPER12 *release[] = {&module};
    (void)callback(xlFree, 1, release, NULL);
    return success;
}
__declspec(dllexport) int WINAPI xlAutoClose(void); // NOLINT(readability-identifier-naming): Excel entry point.
__declspec(dllexport) int WINAPI xlAutoClose(void) { return 1; } // NOLINT(readability-identifier-naming): Excel entry point.
__declspec(dllexport) XLOPER12 *WINAPI xlAddInManagerInfo12(const XLOPER12 *action); // NOLINT(readability-identifier-naming): Excel entry point.
__declspec(dllexport) XLOPER12 *WINAPI xlAddInManagerInfo12(const XLOPER12 *action) { // NOLINT(readability-identifier-naming): Excel entry point.
    static _Thread_local XCHAR text[256];
    if (action != NULL && ((action->xltype == xltypeNum && action->val.num == 1.0) ||
        (action->xltype == xltypeInt && action->val.w == 1))) { string_operand(&result, text, "ricemath thinfilm"); }
    else { result.xltype = xltypeErr; result.val.err = xlerrValue; }
    return &result;
}
