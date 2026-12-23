/* C99 consumer: both inclusion orders with a second header of the same guarded types, and
 * layout checks by negative array size (no C11 needed). Compile only; no link. */
#ifdef ORDER_FIRST
#include "ricemath_thinfilm_uncertain.h"
#include "second_measured_header.h"
#else
#include "second_measured_header.h"
#include "ricemath_thinfilm_uncertain.h"
#endif
#include <stddef.h>

#define CHECK(name, cond) typedef char check_##name[(cond) ? 1 : -1]
CHECK(m64, sizeof(rm_thinfilm_measured) == 16 && offsetof(rm_thinfilm_measured, std_dev) == 8);
CHECK(c64, sizeof(rm_thinfilm_measured_complex) == 32 && offsetof(rm_thinfilm_measured_complex, im) == 16);
CHECK(l64, sizeof(rm_thinfilm_measured_layer) == 48 && offsetof(rm_thinfilm_measured_layer, thickness) == 32);
CHECK(m32, sizeof(rm_thinfilm_measured_f32) == 8 && offsetof(rm_thinfilm_measured_f32, std_dev) == 4);
CHECK(c32, sizeof(rm_thinfilm_measured_complex_f32) == 16 && offsetof(rm_thinfilm_measured_complex_f32, im) == 8);
CHECK(l32, sizeof(rm_thinfilm_measured_layer_f32) == 24 && offsetof(rm_thinfilm_measured_layer_f32, thickness) == 16);

int measured_abi_use(void);
int measured_abi_use(void) {
    rm_thinfilm_measured a = {1.0, 0.01};
    rm_thinfilm_measured b = {1.5, 0.01};
    rm_thinfilm_measured out;
    rm_thinfilm_measured_f32 af = {1.0f, 0.01f};
    rm_thinfilm_measured_f32 bf = {1.5f, 0.01f};
    rm_thinfilm_measured_f32 outf;
    int32_t note[1];
    rm_thinfilm_measured_complex z = {{1.5, 0.0}, {0.01, 0.0}};
    rm_thinfilm_measured_complex outz;
    int32_t note2[2];
    int32_t a1 = rm_thinfilm_brewster_angle_u(a, b, &out, note, NULL);
    int32_t a2 = rm_thinfilm_brewster_angle_f32_u(af, bf, &outf, note, NULL);
    int32_t a3 = rm_thinfilm_normal_index_u(&z, a, &outz, note2, NULL);
    return (int)(a1 + a2 + a3);
}
