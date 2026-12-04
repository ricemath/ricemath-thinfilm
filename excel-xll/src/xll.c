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
static _Thread_local XLOPER12 cells[64];
static XLOPER12 *finish(int32_t code, const double *values, int count) {
    if (code != RM_THINFILM_OK) {
        int32_t kind = rm_thinfilm_error_kind(code);
        result.xltype = xltypeErr;
        result.val.err = (kind == RM_THINFILM_INVALID_INPUT || kind == RM_THINFILM_NO_VALUE) ? xlerrNum : xlerrValue;
    } else if (count == 1) {
        result.xltype = xltypeNum;
        result.val.num = values[0];
    } else {
        for (int i = 0; i < count; ++i) { cells[i].xltype = xltypeNum; cells[i].val.num = values[i]; }
        result.xltype = xltypeMulti;
        result.val.array.lparray = cells;
        result.val.array.rows = 1;
        result.val.array.columns = count;
    }
    return &result;
}
/* Coercions are per-call and released after copying row-major numeric cells. */
static int vector(const XLOPER12 *input, double *out, size_t capacity, size_t *length) {
    if (input == NULL || callback == NULL) { return 0; }
    XLOPER12 converted = {0}; XLOPER12 desired = {.val.w = xltypeMulti, .xltype = xltypeInt};
    XLOPER12 source = *input;
    XLOPER12 *arguments[] = {&source, &desired};
    if (callback(xlCoerce, 2, arguments, &converted) != xlretSuccess) { return 0; }
    int success = 0;
    if ((converted.xltype & ~(uint32_t)xlbitXLFree) == xltypeMulti && converted.val.array.rows >= 0 && converted.val.array.columns >= 0) {
        size_t count = (size_t)converted.val.array.rows * (size_t)converted.val.array.columns;
        if (count <= capacity && converted.val.array.lparray != NULL) {
            success = 1; *length = count;
            for (size_t i = 0; i < count; ++i) {
                const XLOPER12 *cell = &converted.val.array.lparray[i];
                if (cell->xltype == xltypeNum) { out[i] = cell->val.num; }
                else if (cell->xltype == xltypeInt) { out[i] = (double)cell->val.w; }
                else { success = 0; break; }
            }
        }
    }
    if ((converted.xltype & xlbitXLFree) != 0) { XLOPER12 *release[] = {&converted}; (void)callback(xlFree, 1, release, NULL); }
    return success;
}
static int integer(double value, double maximum) {
    return value >= 0 && value <= maximum && (double)(uint64_t)value == value;
}
#define EXPAND(...) __VA_ARGS__
#define SHAPE(name, id, help, type, args, params, body, wire) \
__declspec(dllexport) XLOPER12 *WINAPI xll_##name params; \
__declspec(dllexport) XLOPER12 *WINAPI xll_##name params { double values[64] = {0}; EXPAND body }
#define UDF(name, id, shape, help) shape(name, id, help)
#include "udf_list.h"
#undef UDF
#undef SHAPE
static const struct Registration { const char *procedure; const char *type; const char *name; const char *arguments; const char *help; } registrations[] = {
#define SHAPE(name, id, help, type, args, params, body, wire) {"xll_" #name, type, "THINFILM." #id, args, help},
#define UDF(name, id, shape, help) shape(name, id, help)
#include "udf_list.h"
#undef UDF
#undef SHAPE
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
__declspec(dllexport) int WINAPI xlAutoOpen(void);
__declspec(dllexport) int WINAPI xlAutoOpen(void) {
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
            "", "ricemath thinfilm", "", "", row->help};
        XLOPER12 operands[18] = {0};
        XLOPER12 registered = {0};
        XLOPER12 *arguments[18] = {&module};
        XCHAR buffers[17][256] = {{0}};
        int count = (int)strlen(row->type) + 8;
        for (int j = 1; j < count; ++j) {
            if (j == 5) { operands[j].xltype = xltypeNum; operands[j].val.num = 1; }
            else { string_operand(&operands[j], buffers[j - 1], j < 10 ? texts[j - 1] : row->help); }
            arguments[j] = &operands[j];
        }
        if (callback(xlfRegister, count, arguments, &registered) != xlretSuccess || registered.xltype != xltypeNum) { success = 0; }
    }
    XLOPER12 *release[] = {&module};
    (void)callback(xlFree, 1, release, NULL);
    return success;
}
__declspec(dllexport) int WINAPI xlAutoClose(void);
__declspec(dllexport) int WINAPI xlAutoClose(void) { return 1; }
__declspec(dllexport) XLOPER12 *WINAPI xlAddInManagerInfo12(const XLOPER12 *action);
__declspec(dllexport) XLOPER12 *WINAPI xlAddInManagerInfo12(const XLOPER12 *action) {
    static _Thread_local XCHAR text[256];
    if (action != NULL && ((action->xltype == xltypeNum && action->val.num == 1.0) ||
        (action->xltype == xltypeInt && action->val.w == 1))) { string_operand(&result, text, "ricemath thinfilm"); }
    else { result.xltype = xltypeErr; result.val.err = xlerrValue; }
    return &result;
}
