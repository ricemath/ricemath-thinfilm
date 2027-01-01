/* Check the generated number-form ABI from a C99 caller. */
#include "ricemath_thinfilm.h"
#include <assert.h>
#include <float.h>
#include <stdio.h>

int main(void) {
    rm_ratio out = {7, 9};
    rm_thinfilm_error_detail detail;
    const rm_ratio one = {1, 1};
    const rm_ratio two = {2, 1};
    const rm_ratio nine = {9, 1};
    assert(sizeof(rm_ratio) == 2 * sizeof(int64_t));
    assert(rm_thinfilm_quarter_wave_ar_reflectance_ratio(one, two, nine, &out, &detail) == 0);
    assert(out.num == 25 && out.den == 169 && detail.code == 0);
    assert(rm_thinfilm_quarter_wave_ar_reflectance_i64(1, 2, INT64_MAX, &out, &detail) != 0);
    assert(rm_thinfilm_error_kind(detail.code) == RM_THINFILM_NO_VALUE);
    assert(out.num == 25 && out.den == 169);
    double value = 7.0;
    assert(rm_thinfilm_ideal_ar_index_i64(INT64_C(9007199254740993), 4, &value, &detail) != 0);
    assert(value == 7.0 && detail.code == 257);
    assert(rm_thinfilm_ideal_ar_index_i64(INT32_C(1), INT32_C(4), &value, &detail) == 0);
    assert(value == 2.0);
    const rm_ratio zero_denominator = {1, 0};
    assert(rm_thinfilm_ideal_ar_index_ratio(one, zero_denominator, &value, &detail) != 0);
    assert(value == 2.0 && detail.code == 513);
    float single = 7.0f;
    const float above_range = FLT_MAX * 2.0f;
    assert(rm_thinfilm_ideal_ar_index_f32(above_range, 4.0f, &single, &detail) != 0);
    assert(single == 7.0f);
    puts("C number forms: ok");
    return 0;
}
