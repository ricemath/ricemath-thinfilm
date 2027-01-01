//! Integer and ratio C boundaries preserve exact inputs and caller outputs.
use ricemath_thinfilm_capi::{self as c, RmRatio};

#[test]
fn rounded_forms_refuse_large_integers_and_zero_denominators() {
    let mut out = 42.0_f64;
    // SAFETY: out is aligned and writable; detail is optional.
    // SAFETY: out is aligned and writable; detail is optional.
    assert_ne!(
        // SAFETY: out is aligned and writable; detail is optional.
        unsafe {
            c::rm_thinfilm_ideal_ar_index_i64(
                9_007_199_254_740_993,
                4,
                &raw mut out,
                core::ptr::null_mut(),
            )
        },
        0
    );
    assert_eq!(out.to_bits(), 42.0_f64.to_bits());
    // SAFETY: out is aligned and writable; detail is optional.
    assert_ne!(
        // SAFETY: out is aligned and writable; detail is optional.
        unsafe {
            c::rm_thinfilm_ideal_ar_index_ratio(
                RmRatio {
                    num: 9_007_199_254_740_993,
                    den: 1,
                },
                RmRatio { num: 4, den: 1 },
                &raw mut out,
                core::ptr::null_mut(),
            )
        },
        0
    );
    // SAFETY: out is aligned and writable; detail is optional.
    assert_ne!(
        // SAFETY: out is aligned and writable; detail is optional.
        unsafe {
            c::rm_thinfilm_ideal_ar_index_ratio(
                RmRatio { num: 1, den: 0 },
                RmRatio { num: 4, den: 1 },
                &raw mut out,
                core::ptr::null_mut(),
            )
        },
        0
    );
    assert_eq!(out.to_bits(), 42.0_f64.to_bits());
}
