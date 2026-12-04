/* Own interface declarations, for 64-bit Windows only. No SDK header required. */
#ifndef THINFILM_XLL_ABI_H
#define THINFILM_XLL_ABI_H
#include <stddef.h>
#include <stdint.h>
#include <windows.h>
#if !defined(_WIN64)
#error This XLL supports only 64-bit Windows
#endif
typedef uint16_t XCHAR; // NOLINT(readability-identifier-naming): Excel ABI name.
typedef struct XLOPER12 { // NOLINT(readability-identifier-naming): Excel ABI name.
    union {
        double num;
        XCHAR *str;
        int32_t err;
        int32_t w;
        struct { struct XLOPER12 *lparray; int32_t rows; int32_t columns; } array;
        unsigned char reserved[24];
    } val;
    uint32_t xltype;
} XLOPER12;
/* A single reference needs 2 bytes of count, 2 alignment bytes, and four
 * 32-bit coordinates: 20 bytes. Union alignment is 8, hence 24 bytes;
 * xltype follows at 24 and tail alignment rounds 28 up to 32. */
_Static_assert(sizeof(void *) == 8 && sizeof(XCHAR) == 2, "Windows x64 ABI");
_Static_assert(offsetof(XLOPER12, xltype) == 24, "XLOPER12 type offset");
_Static_assert(sizeof(XLOPER12) == 32, "XLOPER12 size");
enum { xltypeNum = 1, xltypeStr = 2, xltypeErr = 16, xltypeMulti = 64,
       xltypeInt = 2048, xlbitXLFree = 4096, xlbitDLLFree = 16384,
       xlerrValue = 15, xlerrNum = 36, xlretSuccess = 0,
       xlSpecial = 0x4000, xlFree = xlSpecial, xlCoerce = xlSpecial | 2,
       xlGetName = xlSpecial | 9, xlfRegister = 149 };
typedef int (WINAPI *XllCallback)(int, int, XLOPER12 **, XLOPER12 *);
#endif
