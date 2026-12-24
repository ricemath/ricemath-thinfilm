#include <windows.h> // IWYU pragma: keep
#include <minwindef.h>
#include <libloaderapi.h>
#include "xll_abi.h"
#include "ricemath_thinfilm.h"
#include "ricemath_thinfilm_uncertain.h"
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
/* One cell of a coerced array: a number, or a blank cell that counts as 0. */
static int cell_number(const XLOPER12 *cell, double *out, int blank_zero) {
    if (cell->xltype == xltypeNum) { *out = cell->val.num; return 1; }
    if (cell->xltype == xltypeInt) { *out = (double)cell->val.w; return 1; }
    if (blank_zero != 0 && (cell->xltype == xltypeNil || cell->xltype == xltypeMissing)) { *out = 0; return 1; }
    return 0;
}
static int vector_impl(const XLOPER12 *input, double *out, size_t capacity, size_t *length, int blank_zero) {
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
                if (!cell_number(&converted.val.array.lparray[i], &out[i], blank_zero)) { success = 0; break; }
            }
        }
    }
    if ((converted.xltype & xlbitXLFree) != 0) { XLOPER12 *release[] = {&converted}; (void)callback(xlFree, 1, release, NULL); }
    return success;
}
static int vector(const XLOPER12 *input, double *out, size_t capacity, size_t *length) {
    return vector_impl(input, out, capacity, length, 0);
}
static int integer(double value, double maximum) {
    return value >= 0 && value <= maximum && (double)(uint64_t)value == value;
}
/* One number from a cell. A blank standard deviation cell counts as 0. */
static int scalar_cell(const XLOPER12 *input, double *out, int blank_zero) {
    if (input == NULL) { return 0; }
    uint32_t type = input->xltype & ~(uint32_t)(xlbitXLFree | xlbitDLLFree);
    if (type == xltypeNum) { *out = input->val.num; return 1; }
    if (type == xltypeInt) { *out = (double)input->val.w; return 1; }
    if (blank_zero != 0 && (type == xltypeNil || type == xltypeMissing)) { *out = 0; return 1; }
    double one[1] = {0};
    size_t count = 0;
    if (!vector_impl(input, one, 1, &count, blank_zero) || count != 1) { return 0; }
    *out = one[0];
    return 1;
}
/* Calls with uncertainty: one row of value, std_dev and note for each output. */
struct USpec {
    const char *enc;   /* s scalar, c complex, l layer; p polarization, n pair count, o order (exact) */
    size_t n_in;
    size_t n_out;
    const char *names; /* input names, comma separated */
    int32_t (*adapt)(double lead, const double *v, const double *s, double *ov, double *os, int32_t *on);
};
static XLOPER12 *fail_u(int32_t code) {
    uint32_t kind = (uint32_t)code & 0xffU;
    result.xltype = xltypeErr;
    result.val.err = (kind == 1U || kind == 2U || kind == 6U || kind == 7U || kind == 8U) ? xlerrNum : xlerrValue;
    return &result;
}
static size_t put_text(XCHAR *buffer, size_t length, const char *text, size_t count) {
    for (size_t i = 0; i < count && text[i] != '\0' && length < 255; ++i) {
        buffer[length + 1] = (XCHAR)(unsigned char)text[i];
        ++length;
    }
    return length;
}
static const char *name_at(const char *names, size_t index, size_t *length) {
    const char *start = names;
    for (size_t i = 0; i < index; ++i) {
        const char *comma = strchr(start, ',');
        if (comma == NULL) { *length = 0; return start; }
        start = comma + 1;
    }
    const char *end = strchr(start, ',');
    *length = end == NULL ? strlen(start) : (size_t)(end - start);
    return start;
}
static void note_cell(XLOPER12 *cell, XCHAR *buffer, const struct USpec *spec, int32_t note) {
    size_t length = 0;
    if (((uint32_t)note & 0xffU) != 0U) {
        size_t position = (size_t)((uint32_t)note >> 8);
        if (position > 0) {
            size_t count = 0;
            const char *name = name_at(spec->names, position - 1, &count);
            length = put_text(buffer, length, name, count);
            length = put_text(buffer, length, ": ", 2);
        }
        const char *text = rm_thinfilm_uncertain_note_text(note);
        length = put_text(buffer, length, text, strlen(text));
    }
    buffer[0] = (XCHAR)length;
    cell->xltype = xltypeStr;
    cell->val.str = buffer;
}
static size_t width_of(char kind) {
    if (kind == 's') { return 1; }
    return kind == 'c' ? 2U : 3U;
}
/* An exact argument: the polarization, the pair count or the order. */
static int read_exact(char kind, const XLOPER12 *cell, double *lead) {
    if (!scalar_cell(cell, lead, 0)) { return 0; }
    if (kind == 'p') { return *lead == 0 || *lead == 1; }
    return kind == 'o' || integer(*lead, UINT32_MAX);
}
/* A measured argument and its standard deviation: one cell or one range. */
static int read_measured(size_t width, const XLOPER12 *value, const XLOPER12 *dev, double *v, double *s) {
    if (width == 1) { return scalar_cell(value, v, 0) && scalar_cell(dev, s, 1); }
    size_t got = 0;
    if (!vector_impl(value, v, width, &got, 0) || got != width) { return 0; }
    got = 0;
    return vector_impl(dev, s, width, &got, 1) && got == width;
}
static int read_inputs(const struct USpec *spec, const XLOPER12 *const *args, double *lead, double *v, double *s) {
    size_t n = 0;
    size_t dev = strlen(spec->enc);
    for (size_t k = 0; spec->enc[k] != '\0'; ++k) {
        char kind = spec->enc[k];
        if (kind == 'p' || kind == 'n' || kind == 'o') {
            if (!read_exact(kind, args[k], lead)) { return 0; }
            continue;
        }
        size_t width = width_of(kind);
        if (n + width > 32 || !read_measured(width, args[k], args[dev], &v[n], &s[n])) { return 0; }
        ++dev;
        n += width;
    }
    return n == spec->n_in;
}
static XLOPER12 *run_uncertain(const struct USpec *spec, const XLOPER12 *const *args) {
    double lead = 0;
    double v[32] = {0};
    double s[32] = {0};
    if (!read_inputs(spec, args, &lead, v, s)) { return fail_u(1); }
    double out_value[4] = {0};
    double out_std[4] = {0};
    int32_t out_note[4] = {0};
    int32_t code = spec->adapt(lead, v, s, out_value, out_std, out_note);
    if (code != RM_THINFILM_OK) { return fail_u(code); }
    static _Thread_local XCHAR notes[4][256];
    for (size_t o = 0; o < spec->n_out; ++o) {
        XLOPER12 *row = &cells[o * 3];
        note_cell(&row[2], notes[o], spec, out_note[o]);
        if (((uint32_t)out_note[o] & 0xffU) == 2U) {
            row[0].xltype = xltypeErr; row[0].val.err = xlerrNA;
            row[1].xltype = xltypeErr; row[1].val.err = xlerrNA;
        } else {
            row[0].xltype = xltypeNum; row[0].val.num = out_value[o];
            row[1].xltype = xltypeNum; row[1].val.num = out_std[o];
        }
    }
    result.xltype = xltypeMulti;
    result.val.array.lparray = cells;
    result.val.array.rows = (int32_t)spec->n_out;
    result.val.array.columns = 3;
    return &result;
}
#include "udf_u_code.h"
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
#define UDFU(name, id, type, args, help, enc, nargs, nin, nout) {"xll_" #name "_u", type, "THINFILM." #id "_U", args, help},
#include "udf_u_list.h"
#undef UDFU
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
        XLOPER12 operands[32] = {0};
        XLOPER12 registered = {0};
        XLOPER12 *arguments[32] = {&module};
        XCHAR buffers[31][256] = {{0}};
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
