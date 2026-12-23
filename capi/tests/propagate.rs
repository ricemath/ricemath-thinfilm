//! Replay of the `_propagate` C exports against the reference table and the error rules.
#[cfg(test)]
mod tests {
    use ricemath_thinfilm_capi as c;
    use std::ffi::CStr;

    type Detail = c::RmThinfilmErrorDetail;
    const SENTINEL: f64 = 123.5;

    fn detail() -> Detail {
        // SAFETY: the detail struct is plain data; all-zero is a valid value.
        unsafe { core::mem::zeroed() }
    }
    fn close(a: f64, b: f64, tol: f64) -> bool {
        (a - b).abs() <= tol * (1.0 + b.abs())
    }
    fn matrix(n: usize, rho: f64) -> Vec<f64> {
        (0..n * n)
            .map(|k| if k / n == k % n { 1.0 } else { rho })
            .collect()
    }

    /// Brewster and critical angle rows of `tests/data/uncertain_reference.tsv`, through C.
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
            let r = matrix(v.len(), rho);
            let (mut ov, mut os, mut on, mut g) =
                ([0.0; 1], [0.0; 1], [0_i32; 1], vec![0.0; v.len()]);
            let mut d = detail();
            // SAFETY: arrays have the extents of the two-input exports; d is writable.
            let code = unsafe {
                match f[0] {
                    "brewster_angle" => c::rm_thinfilm_brewster_angle_propagate(
                        v.as_ptr(),
                        u.as_ptr(),
                        r.as_ptr(),
                        ov.as_mut_ptr(),
                        os.as_mut_ptr(),
                        on.as_mut_ptr(),
                        g.as_mut_ptr(),
                        &mut d,
                    ),
                    "critical_angle" => c::rm_thinfilm_critical_angle_propagate(
                        v.as_ptr(),
                        u.as_ptr(),
                        r.as_ptr(),
                        ov.as_mut_ptr(),
                        os.as_mut_ptr(),
                        on.as_mut_ptr(),
                        g.as_mut_ptr(),
                        &mut d,
                    ),
                    "refraction_angle" => c::rm_thinfilm_refraction_angle_propagate(
                        v.as_ptr(),
                        u.as_ptr(),
                        r.as_ptr(),
                        ov.as_mut_ptr(),
                        os.as_mut_ptr(),
                        on.as_mut_ptr(),
                        g.as_mut_ptr(),
                        &mut d,
                    ),
                    "interface_reflectance" if f[2] == "S" => {
                        c::rm_thinfilm_interface_reflectance_propagate(
                            0,
                            v.as_ptr(),
                            u.as_ptr(),
                            r.as_ptr(),
                            ov.as_mut_ptr(),
                            os.as_mut_ptr(),
                            on.as_mut_ptr(),
                            g.as_mut_ptr(),
                            &mut d,
                        )
                    }
                    _ => continue,
                }
            };
            assert_eq!(code, 0, "{}", f[0]);
            assert!(close(os[0], sd, 1e-9), "{} sd {} vs {sd}", f[0], os[0]);
            for (a, b) in g.iter().zip(&expect) {
                assert!(close(*a, *b, 1e-9), "{} gradient", f[0]);
            }
            rows += 1;
        }
        assert!(rows >= 6);
    }

    #[test]
    fn nominal_bits_and_exact_inputs() {
        let (v, u) = ([1.0, 1.5], [0.0, 0.0]);
        let (mut ov, mut os, mut on, mut g) = ([0.0; 1], [9.0; 1], [7_i32; 1], [0.0; 2]);
        let mut plain = 0.0;
        // SAFETY: extents match; null detail and correlation are allowed.
        let (code, pcode) = unsafe {
            (
                c::rm_thinfilm_brewster_angle_propagate(
                    v.as_ptr(),
                    u.as_ptr(),
                    core::ptr::null(),
                    ov.as_mut_ptr(),
                    os.as_mut_ptr(),
                    on.as_mut_ptr(),
                    g.as_mut_ptr(),
                    core::ptr::null_mut(),
                ),
                c::rm_thinfilm_brewster_angle(1.0, 1.5, &mut plain, core::ptr::null_mut()),
            )
        };
        assert_eq!((code, pcode, on[0]), (0, 0, 0));
        assert_eq!(ov[0].to_bits(), plain.to_bits());
        assert_eq!(os[0].to_bits(), 0.0_f64.to_bits());
        assert!(g[0] != 0.0 && g[1] != 0.0);
    }

    #[test]
    fn atomic_errors() {
        let v = [1.0, 1.5];
        let check = |u: &[f64; 2], r: Option<&[f64; 4]>, null_out: bool| {
            let (mut ov, mut os, mut on, mut g) =
                ([SENTINEL; 1], [SENTINEL; 1], [99_i32; 1], [SENTINEL; 2]);
            let mut d = detail();
            let rp = r.map_or(core::ptr::null(), |x| x.as_ptr());
            let outp = if null_out {
                core::ptr::null_mut()
            } else {
                ov.as_mut_ptr()
            };
            // SAFETY: extents match; the null output is rejected before any write.
            let code = unsafe {
                c::rm_thinfilm_brewster_angle_propagate(
                    v.as_ptr(),
                    u.as_ptr(),
                    rp,
                    outp,
                    os.as_mut_ptr(),
                    on.as_mut_ptr(),
                    g.as_mut_ptr(),
                    &mut d,
                )
            };
            assert_eq!(
                (ov[0], os[0], on[0], g),
                (SENTINEL, SENTINEL, 99, [SENTINEL; 2])
            );
            (code, d)
        };
        for bad in [-1.0, f64::INFINITY, f64::NAN] {
            let (code, d) = check(&[0.1, bad], None, false);
            assert_eq!(code, 6 + 256 * 2);
            assert_eq!(
                unsafe { CStr::from_ptr(d.field.as_ptr()) }
                    .to_str()
                    .unwrap(),
                "std_dev"
            );
        }
        assert_eq!(check(&[0.1, 0.1], Some(&[1.0, 0.5, 0.2, 1.0]), false).0, 7);
        assert_eq!(check(&[0.1, 0.1], Some(&[1.0, 2.0, 2.0, 1.0]), false).0, 7);
        assert_eq!(check(&[0.1, 0.1], None, true).0, 3 + 256 * 4);
    }

    #[test]
    fn invalid_nominal_input_names_position() {
        let (v, u) = ([1.0, -1.5], [0.1, 0.1]);
        let (mut ov, mut os, mut on) = ([SENTINEL; 1], [SENTINEL; 1], [99_i32; 1]);
        // SAFETY: extents match.
        let code = unsafe {
            c::rm_thinfilm_brewster_angle_propagate(
                v.as_ptr(),
                u.as_ptr(),
                core::ptr::null(),
                ov.as_mut_ptr(),
                os.as_mut_ptr(),
                on.as_mut_ptr(),
                core::ptr::null_mut(),
                core::ptr::null_mut(),
            )
        };
        assert_eq!(code & 255, 1);
        assert_eq!((ov[0], on[0]), (SENTINEL, 99));
    }

    #[test]
    fn jump_gives_partial_result() {
        // r_p conj(r_s) is on the negative real axis: delta wraps, psi is smooth.
        let v = [-1.0, 0.0, 1.0, 0.0];
        let u = [0.001; 4];
        let (mut ov, mut os, mut on, mut g) = ([0.0; 2], [0.0; 2], [0_i32; 2], [0.0; 8]);
        // SAFETY: extents match.
        let code = unsafe {
            c::rm_thinfilm_ellipsometric_angles_propagate(
                v.as_ptr(),
                u.as_ptr(),
                core::ptr::null(),
                ov.as_mut_ptr(),
                os.as_mut_ptr(),
                on.as_mut_ptr(),
                g.as_mut_ptr(),
                core::ptr::null_mut(),
            )
        };
        assert_eq!(code, 0);
        assert!(ov[0].is_finite() && os[0] > 0.0 && on[0] == 0);
        assert!(ov[1].is_nan() && os[1].is_nan() && on[1] == 2 + 256);
        let text = unsafe { CStr::from_ptr(c::rm_thinfilm_uncertain_note_text(on[1])) };
        assert!(text.to_str().unwrap().starts_with("unavailable"));
    }

    #[test]
    fn exact_complex_gradient_and_f32() {
        let v = [1.1_f32, 0.02, 1.5, 0.1, 0.3];
        let u = [0.001_f32; 5];
        let (mut ov, mut os, mut on, mut g) =
            ([0.0_f32; 2], [0.0_f32; 2], [0_i32; 2], [0.0_f32; 10]);
        // SAFETY: extents match.
        let code = unsafe {
            c::rm_thinfilm_fresnel_reflection_propagate_f32(
                0,
                v.as_ptr(),
                u.as_ptr(),
                core::ptr::null(),
                ov.as_mut_ptr(),
                os.as_mut_ptr(),
                on.as_mut_ptr(),
                g.as_mut_ptr(),
                core::ptr::null_mut(),
            )
        };
        assert_eq!(code, 0);
        assert!(os.iter().all(|x| *x > 0.0));
        assert!((g[0] - 0.4778511).abs() < 1e-4);
    }
}
