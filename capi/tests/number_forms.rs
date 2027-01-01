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

#[test]
fn every_listed_form_has_an_export_or_a_documented_reason() {
    // Given the index, when coverage runs, then each form has an export or an explicit exception.
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let table = std::fs::read_to_string(root.join("docs/number-forms.tsv")).unwrap();
    let header = std::fs::read_to_string(root.join("capi/include/ricemath_thinfilm.h")).unwrap();
    let page = std::fs::read_to_string(root.join("docs/c-api.md")).unwrap();
    let section = page
        .split("<!-- number-types:start -->")
        .nth(1)
        .unwrap()
        .split("<!-- number-types:end -->")
        .next()
        .unwrap();
    let exceptions = section.split("The following functions").nth(1).unwrap();
    for line in table.lines().skip(1) {
        let cells: Vec<_> = line.split('\t').collect();
        for (column, suffix) in [(3, "f32"), (5, "ratio"), (6, "i64")] {
            if cells[column] == "-" {
                continue;
            }
            let name = format!("rm_thinfilm_{}_{}(", cells[1], suffix);
            assert!(
                header.contains(&name) || exceptions.contains(&format!("`{}`", cells[1])),
                "no C form or reason for {name}"
            );
        }
    }
}

#[test]
fn exact_results_are_reduced_and_overflow_preserves_output() {
    let mut out = RmRatio { num: 7, den: 9 };
    // SAFETY: out holds one writable ratio; optional detail is null.
    let status = unsafe {
        c::rm_thinfilm_quarter_wave_ar_reflectance_ratio(
            RmRatio { num: -1, den: -1 },
            RmRatio { num: 2, den: 1 },
            RmRatio { num: 9, den: 1 },
            &raw mut out,
            core::ptr::null_mut(),
        )
    };
    assert_eq!(status, 0);
    assert_eq!(out, RmRatio { num: 25, den: 169 });
    // SAFETY: out holds one writable ratio; optional detail is null.
    let status = unsafe {
        c::rm_thinfilm_quarter_wave_ar_reflectance_i64(
            1,
            2,
            i64::MAX,
            &raw mut out,
            core::ptr::null_mut(),
        )
    };
    assert_eq!(c::rm_thinfilm_error_kind(status), c::RM_THINFILM_NO_VALUE);
    assert_eq!(out, RmRatio { num: 25, den: 169 });
    // SAFETY: out holds one writable ratio; optional detail is null.
    let status = unsafe {
        c::rm_thinfilm_quarter_wave_ar_reflectance_i64(
            9_007_199_254_740_993,
            9_007_199_254_740_993,
            9_007_199_254_740_993,
            &raw mut out,
            core::ptr::null_mut(),
        )
    };
    assert_eq!(status, 0);
    assert_eq!(out, RmRatio { num: 0, den: 1 });
}

#[test]
fn range_and_null_errors_preserve_outputs() {
    let mut out = 7.0_f32;
    let above_range = f32::MAX * 2.0;
    // SAFETY: out holds one writable float; optional detail is null.
    let status = unsafe {
        c::rm_thinfilm_ideal_ar_index_f32(above_range, 4.0, &raw mut out, core::ptr::null_mut())
    };
    assert_ne!(status, 0);
    assert_eq!(out.to_bits(), 7.0_f32.to_bits());
    // SAFETY: null is explicitly accepted as an error case by the C boundary.
    let status = unsafe {
        c::rm_thinfilm_ideal_ar_index_i64(1, 4, core::ptr::null_mut(), core::ptr::null_mut())
    };
    assert_eq!(
        c::rm_thinfilm_error_kind(status),
        c::RM_THINFILM_NULL_POINTER
    );
}

#[test]
fn signed_denominators_accept_representable_integral_ratios() {
    let mut out = 0.0_f64;
    // SAFETY: out holds one writable double; optional detail is null.
    let status = unsafe {
        c::rm_thinfilm_brewster_angle_ratio(
            RmRatio {
                num: i64::MIN,
                den: -1,
            },
            RmRatio {
                num: i64::MIN,
                den: -1,
            },
            &raw mut out,
            core::ptr::null_mut(),
        )
    };
    assert_eq!(status, 0);
    let expected = ricemath_thinfilm::brewster_angle(2.0_f64.powi(63), 2.0_f64.powi(63)).unwrap();
    assert_eq!(out.to_bits(), expected.to_bits());
}
