//! Replay of the `_propagate` C exports against the reference table and the error rules.
#[cfg(test)]
mod tests {
    use core::ptr;
    use ricemath_thinfilm_capi as c;
    use std::ffi::CStr;

    type Detail = c::RmThinfilmErrorDetail;
    type F = unsafe extern "C" fn(
        *const f64,
        *const f64,
        *const f64,
        *mut f64,
        *mut f64,
        *mut i32,
        *mut f64,
        *mut Detail,
    ) -> i32;
    const SENTINEL: f64 = 123.5;

    struct Out {
        code: i32,
        value: Vec<f64>,
        std_dev: Vec<f64>,
        note: Vec<i32>,
        gradient: Vec<f64>,
        detail: Detail,
    }

    /// Call one export with sentinel-filled outputs; `null_out` passes a null `out_value`.
    fn run(f: F, v: &[f64], u: &[f64], r: Option<&[f64]>, n_out: usize, null_out: bool) -> Out {
        let mut out = Out {
            code: -1,
            value: vec![SENTINEL; n_out],
            std_dev: vec![SENTINEL; n_out],
            note: vec![99; n_out],
            gradient: vec![SENTINEL; n_out * v.len()],
            // SAFETY: the detail struct is plain data; all-zero is a valid value.
            detail: unsafe { core::mem::zeroed() },
        };
        let rp = r.map_or(ptr::null(), <[f64]>::as_ptr);
        let vp = if null_out {
            ptr::null_mut()
        } else {
            out.value.as_mut_ptr()
        };
        // SAFETY: arrays have the extents of the export; the detail is writable.
        out.code = unsafe {
            f(
                v.as_ptr(),
                u.as_ptr(),
                rp,
                vp,
                out.std_dev.as_mut_ptr(),
                out.note.as_mut_ptr(),
                out.gradient.as_mut_ptr(),
                ptr::from_mut(&mut out.detail),
            )
        };
        out
    }
    fn unchanged(o: &Out) -> bool {
        o.value
            .iter()
            .chain(&o.std_dev)
            .chain(&o.gradient)
            .all(|x| x.to_bits() == SENTINEL.to_bits())
            && o.note.iter().all(|n| *n == 99)
    }
    fn close(a: f64, b: f64, tol: f64) -> bool {
        (a - b).abs() <= tol * (1.0 + b.abs())
    }
    fn matrix(n: usize, rho: f64) -> Vec<f64> {
        (0..n * n)
            .map(|k| if k / n == k % n { 1.0 } else { rho })
            .collect()
    }
    fn field(d: &Detail) -> String {
        // SAFETY: the library writes a nul-terminated field.
        unsafe { CStr::from_ptr(d.field.as_ptr()) }
            .to_str()
            .unwrap_or("")
            .to_owned()
    }

    /// Reference rows of `tests/data/uncertain_reference.tsv` through the C exports.
    #[test]
    fn reference_propagation() {
        let mut rows = 0;
        for row in include_str!("../../tests/data/uncertain_reference.tsv")
            .lines()
            .filter(|s| !s.starts_with('#'))
        {
            let f: Vec<&str> = row.split('\t').collect();
            let nums = |s: &str| -> Vec<f64> { s.split(';').map(|x| x.parse().unwrap()).collect() };
            let (v, u, rho) = (nums(f[3]), nums(f[4]), f[5].parse::<f64>().unwrap());
            let expect = nums(f[6]);
            let sd: f64 = f[7].parse().unwrap();
            let func: F = match f[0] {
                "brewster_angle" => c::rm_thinfilm_brewster_angle_propagate,
                "critical_angle" => c::rm_thinfilm_critical_angle_propagate,
                "refraction_angle" => c::rm_thinfilm_refraction_angle_propagate,
                _ => continue,
            };
            let o = run(func, &v, &u, Some(&matrix(v.len(), rho)), 1, false);
            assert_eq!(o.code, 0, "{}", f[0]);
            assert!(close(o.std_dev[0], sd, 1e-9), "{} sd", f[0]);
            for (a, b) in o.gradient.iter().zip(&expect) {
                assert!(close(*a, *b, 1e-9), "{} gradient", f[0]);
            }
            rows += 1;
        }
        assert!(rows >= 6);
    }

    /// `ellipsometric_angles` is propagated by hand: replay its own mpmath rows.
    #[test]
    fn ellipsometric_angles_reference() {
        let mut rows = 0;
        for row in include_str!("../../tests/data/uncertain_reference.tsv")
            .lines()
            .filter(|s| s.starts_with("ellipsometric_angles\t"))
        {
            let f: Vec<&str> = row.split('\t').collect();
            let nums = |s: &str| -> Vec<f64> { s.split(';').map(|x| x.parse().unwrap()).collect() };
            let (v, u, rho) = (nums(f[3]), nums(f[4]), f[5].parse::<f64>().unwrap());
            let k: usize = f[1].parse().unwrap();
            let expect = nums(f[6]);
            let sd: f64 = f[7].parse().unwrap();
            let o = run(
                c::rm_thinfilm_ellipsometric_angles_propagate,
                &v,
                &u,
                Some(&matrix(4, rho)),
                2,
                false,
            );
            assert_eq!(o.code, 0);
            assert!(close(o.std_dev[k], sd, 1e-9), "sd {k}");
            for (a, b) in o.gradient[k * 4..k * 4 + 4].iter().zip(&expect) {
                assert!(close(*a, *b, 1e-9), "gradient {k}: {a} {b}");
            }
            rows += 1;
        }
        assert_eq!(rows, 4);
    }

    #[test]
    fn nominal_bits_and_exact_inputs() {
        let o = run(
            c::rm_thinfilm_brewster_angle_propagate,
            &[1.0, 1.5],
            &[0.0; 2],
            None,
            1,
            false,
        );
        let mut plain = 0.0;
        // SAFETY: the output is writable; a null detail is allowed.
        let pcode = unsafe {
            c::rm_thinfilm_brewster_angle(1.0, 1.5, ptr::from_mut(&mut plain), ptr::null_mut())
        };
        assert_eq!((o.code, pcode, o.note[0]), (0, 0, 0));
        assert_eq!(o.value[0].to_bits(), plain.to_bits());
        assert_eq!(o.std_dev[0].to_bits(), 0.0_f64.to_bits());
        assert!(o.gradient[0] != 0.0 && o.gradient[1] != 0.0);
    }

    #[test]
    fn atomic_errors() {
        let f = c::rm_thinfilm_brewster_angle_propagate;
        for bad in [-1.0, f64::INFINITY, f64::NAN] {
            let o = run(f, &[1.0, 1.5], &[0.1, bad], None, 1, false);
            assert_eq!(o.code, 6 + 256 * 2);
            assert_eq!(field(&o.detail), "std_dev");
            assert!(unchanged(&o));
        }
        for r in [[1.0, 0.5, 0.2, 1.0], [1.0, 2.0, 2.0, 1.0]] {
            let o = run(f, &[1.0, 1.5], &[0.1; 2], Some(&r), 1, false);
            assert_eq!(o.code, 7);
            assert!(unchanged(&o));
        }
        let o = run(f, &[1.0, 1.5], &[0.1; 2], None, 1, true);
        assert_eq!(o.code, 3 + 256 * 4);
        assert!(unchanged(&o));
        let o = run(f, &[1.0, -1.5], &[0.1; 2], None, 1, false);
        assert_eq!(o.code & 255, 1);
        assert!(unchanged(&o));
    }

    #[test]
    fn jump_gives_partial_result() {
        // r_p conj(r_s) is on the negative real axis: delta wraps, psi is smooth.
        let o = run(
            c::rm_thinfilm_ellipsometric_angles_propagate,
            &[-1.0, 0.0, 1.0, 0.0],
            &[0.001; 4],
            None,
            2,
            false,
        );
        assert_eq!(o.code, 0);
        assert!(o.value[0].is_finite() && o.std_dev[0] > 0.0 && o.note[0] == 0);
        assert!(o.value[1].is_nan() && o.std_dev[1].is_nan() && o.note[1] == 2 + 256);
        // SAFETY: the returned text is static and nul-terminated.
        let text = unsafe { CStr::from_ptr(c::rm_thinfilm_uncertain_note_text(o.note[1])) };
        assert!(text.to_str().unwrap().starts_with("unavailable"));
    }

    #[test]
    fn complex_output_f32() {
        let v = [1.1_f32, 0.02, 1.5, 0.1, 0.3];
        let u = [0.001_f32; 5];
        let (mut ov, mut os, mut on, mut g) =
            ([0.0_f32; 2], [0.0_f32; 2], [0_i32; 2], [0.0_f32; 10]);
        // SAFETY: extents match; null correlation and detail are allowed.
        let code = unsafe {
            c::rm_thinfilm_fresnel_reflection_propagate_f32(
                0,
                v.as_ptr(),
                u.as_ptr(),
                ptr::null(),
                ov.as_mut_ptr(),
                os.as_mut_ptr(),
                on.as_mut_ptr(),
                g.as_mut_ptr(),
                ptr::null_mut(),
            )
        };
        assert_eq!(code, 0);
        assert!(os.iter().all(|x| *x > 0.0));
        assert!((g[0] - 0.477_851_1).abs() < 1e-4);
    }
}
