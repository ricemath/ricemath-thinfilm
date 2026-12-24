// C++ consumer: both inclusion orders with a second header of the same guarded types.
#if defined(ORDER_FIRST)
#include "ricemath_thinfilm_uncertain.h"
#include "second_measured_header.h"
#else
#include "second_measured_header.h"
#include "ricemath_thinfilm_uncertain.h"
#endif
#include <cstddef>

static_assert(sizeof(rm_thinfilm_measured) == 16 && offsetof(rm_thinfilm_measured, std_dev) == 8, "m64");
static_assert(sizeof(rm_thinfilm_measured_complex) == 32 && offsetof(rm_thinfilm_measured_complex, im) == 16, "c64");
static_assert(sizeof(rm_thinfilm_measured_layer) == 48 && offsetof(rm_thinfilm_measured_layer, thickness) == 32, "l64");
static_assert(sizeof(rm_thinfilm_measured_f32) == 8 && offsetof(rm_thinfilm_measured_f32, std_dev) == 4, "m32");
static_assert(sizeof(rm_thinfilm_measured_complex_f32) == 16 && offsetof(rm_thinfilm_measured_complex_f32, im) == 8, "c32");
static_assert(sizeof(rm_thinfilm_measured_layer_f32) == 24 && offsetof(rm_thinfilm_measured_layer_f32, thickness) == 16, "l32");

int measured_abi_use() {
    rm_thinfilm_measured a = {1.0, 0.01}, b = {1.5, 0.01}, out;
    int32_t note[1];
    return static_cast<int>(rm_thinfilm_brewster_angle_u(a, b, &out, note, nullptr));
}
