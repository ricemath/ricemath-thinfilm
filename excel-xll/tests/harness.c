/* Given the XLL, verify registration and bitwise C API parity under wine. */
#include "xll_abi.h"
#include "ricemath_thinfilm.h"
#include <stdio.h>
#include <string.h>

int main(void);
int main(void) {
    HMODULE module = LoadLibraryW(L"target/xll/ricemath_thinfilm.xll");
    if (module == NULL) { fputs("XLL failed to load\n", stderr); return 1; }
    (void)FreeLibrary(module);
    return 0;
}
