//! Measured `_u` and `_f32_u` C exports: coverage, reference replay, atomic errors, notes,
//! frozen layouts, shared guarded types in C99 and C++, and four-thread use.
//! The dispatchers at the end are generated from the plain prototypes.
#[cfg(test)]
mod tests {
    use core::mem::{offset_of, size_of};
    use core::ptr;
    use ricemath_thinfilm_capi as c;
    use ricemath_thinfilm_capi::{Measured, MeasuredComplex, MeasuredLayer};
    use std::ffi::CStr;

    type Detail = c::RmThinfilmErrorDetail;
    const SENT: f64 = 123.5;
    const SENT32: f32 = 123.5;
    const HEADER: &str = include_str!("../include/ricemath_thinfilm_uncertain.h");

    fn close(a: f64, b: f64, tol: f64) -> bool {
        (a - b).abs() <= tol * (1.0 + b.abs())
    }
    fn zero_detail() -> Detail {
        // SAFETY: the detail struct is plain data; all-zero is a valid value.
        unsafe { core::mem::zeroed() }
    }
    fn out_len(name: &str) -> usize {
        OUT_LEN
            .iter()
            .find(|(n, _)| *n == name)
            .map_or(0, |(_, k)| *k)
    }
    fn pol_code(p: &str) -> i32 {
        i32::from(p == "P")
    }

    /// Result of one measured call on sentinel-filled output memory.
    struct Run {
        code: i32,
        value: Vec<f64>,
        std_dev: Vec<f64>,
        note: Vec<i32>,
        touched: bool,
    }
    fn run64(name: &str, pol: i32, v: &[f64], u: &[f64]) -> Option<Run> {
        let k = out_len(name);
        let mut out = vec![
            Measured {
                value: SENT,
                std_dev: SENT
            };
            k
        ];
        let mut note = vec![99_i32; k];
        let code = call_f64(name, pol, v, u, &mut out, &mut note)?;
        Some(Run {
            code,
            value: out.iter().map(|m| m.value).collect(),
            std_dev: out.iter().map(|m| m.std_dev).collect(),
            touched: out.iter().any(|m| {
                m.value.to_bits() != SENT.to_bits() || m.std_dev.to_bits() != SENT.to_bits()
            }) || note.iter().any(|n| *n != 99),
            note,
        })
    }
    fn run32(name: &str, pol: i32, v: &[f32], u: &[f32]) -> Option<Run> {
        let k = out_len(name);
        let mut out = vec![
            Measured {
                value: SENT32,
                std_dev: SENT32
            };
            k
        ];
        let mut note = vec![99_i32; k];
        let code = call_f32(name, pol, v, u, &mut out, &mut note)?;
        Some(Run {
            code,
            value: out.iter().map(|m| f64::from(m.value)).collect(),
            std_dev: out.iter().map(|m| f64::from(m.std_dev)).collect(),
            touched: out.iter().any(|m| {
                m.value.to_bits() != SENT32.to_bits() || m.std_dev.to_bits() != SENT32.to_bits()
            }) || note.iter().any(|n| *n != 99),
            note,
        })
    }
    fn nums<T: core::str::FromStr>(s: &str) -> Vec<T> {
        s.split(';').filter_map(|x| x.parse().ok()).collect()
    }

    /// Scenario 'Complete measured API'.
    #[test]
    fn complete_measured_api() {
        let mut count = 0;
        for line in HEADER.lines().filter(|l| l.contains("_propagate(")) {
            let name = line
                .split("rm_thinfilm_")
                .nth(1)
                .and_then(|s| s.split("_propagate(").next())
                .unwrap();
            if line.contains("_propagate_f32(") {
                continue;
            }
            for decl in [
                format!("int32_t rm_thinfilm_{name}_u("),
                format!("int32_t rm_thinfilm_{name}_f32_u("),
            ] {
                assert!(HEADER.contains(&decl), "{decl}");
            }
            assert!(out_len(name) >= 1, "dispatcher has {name}");
            count += 1;
        }
        assert_eq!(count, OUT_LEN.len());
        assert!(count >= 38);
        // Placement: measured output, then note, then the trailing error detail.
        assert!(HEADER.contains(
            "rm_thinfilm_measured *out, int32_t *note, rm_thinfilm_error_detail *detail);"
        ));
        // Plain order is kept: polarization, then ambient, film, substrate, wavelength, angle.
        assert!(HEADER.contains("int32_t rm_thinfilm_film_reflection_u(int32_t polarization, rm_thinfilm_measured ambient, const rm_thinfilm_measured_layer *film, const rm_thinfilm_measured_complex *substrate, rm_thinfilm_measured wavelength, rm_thinfilm_measured angle, rm_thinfilm_measured_complex *out, int32_t *note,"));
    }

    /// Scenario 'Both forms replay the reference': every independent row, both precisions.
    #[test]
    fn both_forms_replay_the_reference() {
        let mut rows = 0;
        for row in include_str!("../../tests/data/uncertain_reference.tsv")
            .lines()
            .filter(|s| !s.starts_with('#'))
        {
            let f: Vec<&str> = row.split('\t').collect();
            if f[5].parse::<f64>().unwrap() != 0.0 {
                continue;
            }
            let (v, u): (Vec<f64>, Vec<f64>) = (nums(f[3]), nums(f[4]));
            let (v32, u32s): (Vec<f32>, Vec<f32>) = (nums(f[3]), nums(f[4]));
            let k: usize = f[1].parse().unwrap();
            let sd: f64 = f[7].parse().unwrap();
            let pol = pol_code(f[2]);
            let r = run64(f[0], pol, &v, &u).unwrap_or_else(|| panic!("{}", f[0]));
            assert_eq!(r.code, 0, "{}", f[0]);
            assert!(
                close(r.std_dev[k], sd, 1e-9),
                "{} f64 sd {} {sd}",
                f[0],
                r.std_dev[k]
            );
            let r32 = run32(f[0], pol, &v32, &u32s).unwrap();
            assert_eq!(r32.code, 0, "{} f32", f[0]);
            assert!(
                close(r32.std_dev[k], sd, 2e-2),
                "{} f32 sd {} {sd}",
                f[0],
                r32.std_dev[k]
            );
            assert!(close(r32.value[k], r.value[k], 1e-3), "{} f32 value", f[0]);
            rows += 1;
        }
        assert!(rows >= 30, "{rows}");
    }

    /// The nominal value has the bits of the plain call, in both precisions.
    #[test]
    fn nominal_bits_match_plain() {
        let mut plain = 0.0_f64;
        let mut plain32 = 0.0_f32;
        // SAFETY: the output is writable; a null detail is allowed.
        let code =
            unsafe { c::rm_thinfilm_brewster_angle(1.0, 1.5, &raw mut plain, ptr::null_mut()) };
        assert_eq!(code, 0);
        // SAFETY: the output is writable; a null detail is allowed.
        let code = unsafe {
            c::rm_thinfilm_brewster_angle_f32(1.0, 1.5, &raw mut plain32, ptr::null_mut())
        };
        assert_eq!(code, 0);
        let r = run64("brewster_angle", 0, &[1.0, 1.5], &[0.0, 0.0]).unwrap();
        assert_eq!((r.code, r.note[0]), (0, 0));
        assert_eq!(r.value[0].to_bits(), plain.to_bits());
        assert_eq!(r.std_dev[0].to_bits(), 0.0_f64.to_bits());
        let r = run32("brewster_angle", 0, &[1.0, 1.5], &[0.0, 0.0]).unwrap();
        assert_eq!(r.value[0].to_bits(), f64::from(plain32).to_bits());
        // A complex output: fresnel_reflection with a measured complex pair.
        let (inc, tra) = (
            c::RmThinfilmComplex { re: 1.0, im: 0.0 },
            c::RmThinfilmComplex { re: 1.5, im: 0.1 },
        );
        let mut p = c::RmThinfilmComplex { re: 0.0, im: 0.0 };
        // SAFETY: pointers are valid; a null detail is allowed.
        let status = unsafe {
            c::rm_thinfilm_fresnel_reflection(
                0,
                &raw const inc,
                &raw const tra,
                0.3,
                &raw mut p,
                ptr::null_mut(),
            )
        };
        assert_eq!(status, 0);
        let r = run64(
            "fresnel_reflection",
            0,
            &[1.0, 0.0, 1.5, 0.1, 0.3],
            &[0.0; 5],
        )
        .unwrap();
        assert_eq!(
            (r.value[0].to_bits(), r.value[1].to_bits()),
            (p.re.to_bits(), p.im.to_bits())
        );
    }

    /// Scenario 'Measured errors are atomic'.
    #[test]
    fn measured_errors_are_atomic() {
        for bad in [-1.0, f64::INFINITY, f64::NAN] {
            let r = run64("brewster_angle", 0, &[1.0, 1.5], &[0.1, bad]).unwrap();
            assert_eq!(r.code, 6 + 256 * 2);
            assert!(!r.touched);
        }
        for bad in [-1.0, f32::INFINITY, f32::NAN] {
            let r = run32("brewster_angle", 0, &[1.0, 1.5], &[0.1, bad]).unwrap();
            assert_eq!(r.code, 6 + 256 * 2);
            assert!(!r.touched);
        }
        for bad in [f64::NAN, f64::INFINITY, -1.5, 0.0] {
            let r = run64("brewster_angle", 0, &[1.0, bad], &[0.1; 2]).unwrap();
            assert_eq!(r.code & 255, 1, "nominal {bad}");
            assert!(!r.touched);
        }
        // The detail names the field of the failing std_dev.
        let mut d = zero_detail();
        let (a, b) = (
            Measured {
                value: 1.0,
                std_dev: 0.1,
            },
            Measured {
                value: 1.5,
                std_dev: -1.0,
            },
        );
        let (mut out, mut note) = (
            Measured {
                value: SENT,
                std_dev: SENT,
            },
            [99_i32],
        );
        // SAFETY: pointers are valid for the declared extents.
        let code = unsafe {
            c::rm_thinfilm_brewster_angle_u(a, b, &raw mut out, note.as_mut_ptr(), &raw mut d)
        };
        assert_eq!(code, 6 + 256 * 2);
        // SAFETY: the library writes a nul-terminated field.
        let field = unsafe { CStr::from_ptr(d.field.as_ptr()) };
        assert_eq!(field.to_str().unwrap(), "std_dev");
        assert_eq!((out.value.to_bits(), note[0]), (SENT.to_bits(), 99));
        // Required null pointers: out is argument 2, note is argument 3.
        let ok = Measured {
            value: 1.5,
            std_dev: 0.0,
        };
        // SAFETY: a null output is rejected before any access.
        let code = unsafe {
            c::rm_thinfilm_brewster_angle_u(a, ok, ptr::null_mut(), note.as_mut_ptr(), &raw mut d)
        };
        assert_eq!(code, 3 + 256 * 3);
        // SAFETY: a null note is rejected before any access.
        let code = unsafe {
            c::rm_thinfilm_brewster_angle_u(a, ok, &raw mut out, ptr::null_mut(), ptr::null_mut())
        };
        assert_eq!(code, 3 + 256 * 4);
        assert_eq!((out.value.to_bits(), note[0]), (SENT.to_bits(), 99));
        // A required complex pointer that is null.
        let mut cx = MeasuredComplex { re: ok, im: ok };
        let mut n2 = [99_i32; 2];
        // SAFETY: the null input pointer is rejected before any access.
        let code = unsafe {
            c::rm_thinfilm_normal_index_u(
                ptr::null(),
                ok,
                &raw mut cx,
                n2.as_mut_ptr(),
                ptr::null_mut(),
            )
        };
        assert_eq!(code, 3 + 256);
        assert_eq!((cx.re.value.to_bits(), n2), (1.5_f64.to_bits(), [99, 99]));
        // A jump leaving no usable output: delta only, no psi, is never all unavailable; use an
        // invalid domain instead (ambient not positive) and check the memory again.
        let r = run64("ideal_ar_index", 0, &[-1.0, 1.5], &[0.0; 2]).unwrap();
        assert_ne!(r.code, 0);
        assert!(!r.touched);
    }

    /// Scenario 'Measured notes preserve availability'.
    #[test]
    fn measured_notes_preserve_availability() {
        // Phase wrap: delta is unavailable, psi stays; status 0.
        for r in [
            run64(
                "ellipsometric_angles",
                0,
                &[-1.0, 0.0, 1.0, 0.0],
                &[0.001; 4],
            )
            .unwrap(),
            run32(
                "ellipsometric_angles",
                0,
                &[-1.0, 0.0, 1.0, 0.0],
                &[0.001; 4],
            )
            .unwrap(),
        ] {
            assert_eq!(r.code, 0);
            assert!(r.value[0].is_finite() && r.std_dev[0] > 0.0 && r.note[0] == 0);
            assert!(r.value[1].is_nan() && r.std_dev[1].is_nan() && r.note[1] == 2 + 256);
            // SAFETY: the returned text is static and nul-terminated.
            let text = unsafe { CStr::from_ptr(c::rm_thinfilm_uncertain_note_text(r.note[1])) };
            assert!(text.to_str().unwrap().starts_with("unavailable"));
        }
        // Near a limit: the critical angle of 1.5 over 1.499 reaches the limit of the sine.
        let r = run64("critical_angle", 0, &[1.5, 1.499], &[0.001, 0.001]).unwrap();
        assert_eq!(r.code, 0);
        assert_eq!(r.note[0] & 255, 1, "near_limit note {}", r.note[0]);
        assert!(r.note[0] >> 8 >= 1);
        // SAFETY: the returned text is static and nul-terminated.
        let text = unsafe { CStr::from_ptr(c::rm_thinfilm_uncertain_note_text(r.note[0])) };
        assert!(text.to_str().unwrap().starts_with("near_limit"));
        let r = run32("critical_angle", 0, &[1.5, 1.499], &[0.001, 0.001]).unwrap();
        assert_eq!((r.code, r.note[0] & 255), (0, 1));
        // The propagate form gives the same note code.
        let (v, u) = ([1.5, 1.499], [0.001, 0.001]);
        let (mut ov, mut os, mut on) = ([0.0_f64], [0.0_f64], [0_i32]);
        // SAFETY: extents match; null correlation, gradient and detail are allowed.
        let code = unsafe {
            c::rm_thinfilm_critical_angle_propagate(
                v.as_ptr(),
                u.as_ptr(),
                ptr::null(),
                ov.as_mut_ptr(),
                os.as_mut_ptr(),
                on.as_mut_ptr(),
                ptr::null_mut(),
                ptr::null_mut(),
            )
        };
        let r = run64("critical_angle", 0, &v, &u).unwrap();
        assert_eq!(
            (code, on[0], ov[0].to_bits(), os[0].to_bits()),
            (0, r.note[0], r.value[0].to_bits(), r.std_dev[0].to_bits())
        );
    }

    /// Scenario 'Shared types and frozen ABI': sizes and offsets in Rust.
    #[test]
    fn frozen_layouts() {
        assert_eq!(
            (
                size_of::<Measured<f64>>(),
                size_of::<MeasuredComplex<f64>>(),
                size_of::<MeasuredLayer<f64>>()
            ),
            (16, 32, 48)
        );
        assert_eq!(
            (
                size_of::<Measured<f32>>(),
                size_of::<MeasuredComplex<f32>>(),
                size_of::<MeasuredLayer<f32>>()
            ),
            (8, 16, 24)
        );
        assert_eq!(
            (
                offset_of!(Measured<f64>, std_dev),
                offset_of!(MeasuredComplex<f64>, im),
                offset_of!(MeasuredLayer<f64>, thickness)
            ),
            (8, 16, 32)
        );
        assert_eq!(
            (
                offset_of!(Measured<f32>, std_dev),
                offset_of!(MeasuredComplex<f32>, im),
                offset_of!(MeasuredLayer<f32>, thickness)
            ),
            (4, 8, 16)
        );
    }

    /// Compile one C or C++ file with both inclusion orders; skip only when no compiler exists.
    fn compile(compiler: &str, std: &str, file: &str, order: &str) {
        let dir = env!("CARGO_MANIFEST_DIR");
        let out = std::env::temp_dir().join(format!(
            "rm_measured_{}_{order}_{}.o",
            compiler.replace('+', "p"),
            std::process::id()
        ));
        let result = std::process::Command::new(compiler)
            .args([
                std,
                "-Wall",
                "-Wextra",
                "-Werror",
                "-pedantic",
                "-c",
                &format!("{dir}/tests/{file}"),
                "-o",
            ])
            .arg(&out)
            .arg(format!("-DORDER_{order}=1"))
            .arg(format!("-I{dir}/include"))
            .arg(format!("-I{dir}/tests"))
            .output();
        match result {
            Err(_) => {
                assert_ne!(
                    std::env::var("RICEMATH_REPO_TESTS").as_deref(),
                    Ok("1"),
                    "MISSING TOOL: {compiler}"
                );
                eprintln!("{compiler} not found; skipped");
            }
            Ok(o) => assert!(
                o.status.success(),
                "{compiler} {order}: {}",
                String::from_utf8_lossy(&o.stderr)
            ),
        }
        drop(std::fs::remove_file(out));
    }

    /// Scenario 'Shared types and frozen ABI': C99 and C++ with a second header of the same guards.
    #[test]
    fn c99_and_cpp_consumers_share_guarded_types() {
        for order in ["FIRST", "SECOND"] {
            compile("cc", "-std=c99", "measured_abi.c", order);
            compile("c++", "-std=c++11", "measured_abi.cpp", order);
        }
    }

    /// Scenario 'Four-thread uncertainty calls'.
    #[test]
    fn four_threads_get_independent_results() {
        let expect = run64(
            "ellipsometric_angles",
            0,
            &[-1.0, 0.0, 1.0, 0.0],
            &[0.001; 4],
        )
        .unwrap();
        let ref_b = run64("brewster_angle", 0, &[1.0, 1.5], &[0.01, 0.02]).unwrap();
        let texts: Vec<usize> = std::thread::scope(|s| {
            let hs: Vec<_> = (0..4)
                .map(|t| {
                    let (expect, ref_b) = (&expect, &ref_b);
                    s.spawn(move || {
                        let mut first = 0_usize;
                        for i in 0..300 {
                            let scale = 1.0 + f64::from(t);
                            let r = run64("brewster_angle", 0, &[1.0, 1.5], &[0.01, 0.02]).unwrap();
                            assert_eq!(
                                (r.code, r.value[0].to_bits(), r.std_dev[0].to_bits()),
                                (0, ref_b.value[0].to_bits(), ref_b.std_dev[0].to_bits())
                            );
                            let w = run32(
                                "ellipsometric_angles",
                                0,
                                &[-1.0, 0.0, 1.0, 0.0],
                                &[0.001; 4],
                            )
                            .unwrap();
                            assert_eq!((w.code, w.note.clone()), (0, expect.note.clone()));
                            let own =
                                run64("brewster_angle", 0, &[1.0, 1.5], &[0.01 * scale, 0.02])
                                    .unwrap();
                            assert!(own.std_dev[0] > 0.0 && own.code == 0);
                            let e = run64("brewster_angle", 0, &[1.0, 1.5], &[0.01, -1.0]).unwrap();
                            assert!(e.code == 6 + 512 && !e.touched);
                            // SAFETY: the returned text is static; the pointer is stable.
                            let p = c::rm_thinfilm_uncertain_note_text(expect.note[1]) as usize;
                            if i == 0 {
                                first = p;
                            }
                            assert_eq!(p, first);
                        }
                        first
                    })
                })
                .collect();
            hs.into_iter().map(|h| h.join().unwrap()).collect()
        });
        assert!(texts.iter().all(|p| *p == texts[0]));
    }

    /// Generated dispatch, part 0.
    fn call_f64_0(
        name: &str,
        pol: i32,
        v: &[f64],
        u: &[f64],
        out: &mut [Measured<f64>],
        note: &mut [i32],
    ) -> Option<i32> {
        let _ = pol;
        let m = |i: usize| Measured {
            value: v[i],
            std_dev: u[i],
        };
        Some(match name {
            "brewster_angle" => {
                let incident = m(0);
                let transmitted = m(1);
                // SAFETY: every pointer is valid for the extents of the export; detail is null.
                unsafe {
                    c::rm_thinfilm_brewster_angle_u(
                        incident,
                        transmitted,
                        out.as_mut_ptr(),
                        note.as_mut_ptr(),
                        ptr::null_mut(),
                    )
                }
            }
            "critical_angle" => {
                let incident = m(0);
                let transmitted = m(1);
                // SAFETY: every pointer is valid for the extents of the export; detail is null.
                unsafe {
                    c::rm_thinfilm_critical_angle_u(
                        incident,
                        transmitted,
                        out.as_mut_ptr(),
                        note.as_mut_ptr(),
                        ptr::null_mut(),
                    )
                }
            }
            "refraction_angle" => {
                let incident = m(0);
                let transmitted = m(1);
                let angle = m(2);
                // SAFETY: every pointer is valid for the extents of the export; detail is null.
                unsafe {
                    c::rm_thinfilm_refraction_angle_u(
                        incident,
                        transmitted,
                        angle,
                        out.as_mut_ptr(),
                        note.as_mut_ptr(),
                        ptr::null_mut(),
                    )
                }
            }
            "normal_index" => {
                let index = MeasuredComplex { re: m(0), im: m(1) };
                let tangential_index = m(2);
                // SAFETY: every pointer is valid for the extents of the export; detail is null.
                unsafe {
                    c::rm_thinfilm_normal_index_u(
                        ptr::from_ref(&index),
                        tangential_index,
                        out.as_mut_ptr().cast(),
                        note.as_mut_ptr(),
                        ptr::null_mut(),
                    )
                }
            }
            _ => return None,
        })
    }
    /// Generated dispatch, part 1.
    fn call_f64_1(
        name: &str,
        pol: i32,
        v: &[f64],
        u: &[f64],
        out: &mut [Measured<f64>],
        note: &mut [i32],
    ) -> Option<i32> {
        let _ = pol;
        let m = |i: usize| Measured {
            value: v[i],
            std_dev: u[i],
        };
        Some(match name {
            "fresnel_reflection" => {
                let incident = MeasuredComplex { re: m(0), im: m(1) };
                let transmitted = MeasuredComplex { re: m(2), im: m(3) };
                let tangential_index = m(4);
                // SAFETY: every pointer is valid for the extents of the export; detail is null.
                unsafe {
                    c::rm_thinfilm_fresnel_reflection_u(
                        pol,
                        ptr::from_ref(&incident),
                        ptr::from_ref(&transmitted),
                        tangential_index,
                        out.as_mut_ptr().cast(),
                        note.as_mut_ptr(),
                        ptr::null_mut(),
                    )
                }
            }
            "fresnel_transmission" => {
                let incident = MeasuredComplex { re: m(0), im: m(1) };
                let transmitted = MeasuredComplex { re: m(2), im: m(3) };
                let tangential_index = m(4);
                // SAFETY: every pointer is valid for the extents of the export; detail is null.
                unsafe {
                    c::rm_thinfilm_fresnel_transmission_u(
                        pol,
                        ptr::from_ref(&incident),
                        ptr::from_ref(&transmitted),
                        tangential_index,
                        out.as_mut_ptr().cast(),
                        note.as_mut_ptr(),
                        ptr::null_mut(),
                    )
                }
            }
            "interface_reflectance" => {
                let incident = MeasuredComplex { re: m(0), im: m(1) };
                let transmitted = MeasuredComplex { re: m(2), im: m(3) };
                let tangential_index = m(4);
                // SAFETY: every pointer is valid for the extents of the export; detail is null.
                unsafe {
                    c::rm_thinfilm_interface_reflectance_u(
                        pol,
                        ptr::from_ref(&incident),
                        ptr::from_ref(&transmitted),
                        tangential_index,
                        out.as_mut_ptr(),
                        note.as_mut_ptr(),
                        ptr::null_mut(),
                    )
                }
            }
            "interface_transmittance" => {
                let incident = MeasuredComplex { re: m(0), im: m(1) };
                let transmitted = MeasuredComplex { re: m(2), im: m(3) };
                let tangential_index = m(4);
                // SAFETY: every pointer is valid for the extents of the export; detail is null.
                unsafe {
                    c::rm_thinfilm_interface_transmittance_u(
                        pol,
                        ptr::from_ref(&incident),
                        ptr::from_ref(&transmitted),
                        tangential_index,
                        out.as_mut_ptr(),
                        note.as_mut_ptr(),
                        ptr::null_mut(),
                    )
                }
            }
            _ => return None,
        })
    }
    /// Generated dispatch, part 2.
    fn call_f64_2(
        name: &str,
        pol: i32,
        v: &[f64],
        u: &[f64],
        out: &mut [Measured<f64>],
        note: &mut [i32],
    ) -> Option<i32> {
        let _ = pol;
        let m = |i: usize| Measured {
            value: v[i],
            std_dev: u[i],
        };
        Some(match name {
            "film_reflection" => {
                let ambient = m(0);
                let film = MeasuredLayer {
                    index: MeasuredComplex { re: m(1), im: m(2) },
                    thickness: m(3),
                };
                let substrate = MeasuredComplex { re: m(4), im: m(5) };
                let wavelength = m(6);
                let angle = m(7);
                // SAFETY: every pointer is valid for the extents of the export; detail is null.
                unsafe {
                    c::rm_thinfilm_film_reflection_u(
                        pol,
                        ambient,
                        ptr::from_ref(&film),
                        ptr::from_ref(&substrate),
                        wavelength,
                        angle,
                        out.as_mut_ptr().cast(),
                        note.as_mut_ptr(),
                        ptr::null_mut(),
                    )
                }
            }
            "film_transmission" => {
                let ambient = m(0);
                let film = MeasuredLayer {
                    index: MeasuredComplex { re: m(1), im: m(2) },
                    thickness: m(3),
                };
                let substrate = MeasuredComplex { re: m(4), im: m(5) };
                let wavelength = m(6);
                let angle = m(7);
                // SAFETY: every pointer is valid for the extents of the export; detail is null.
                unsafe {
                    c::rm_thinfilm_film_transmission_u(
                        pol,
                        ambient,
                        ptr::from_ref(&film),
                        ptr::from_ref(&substrate),
                        wavelength,
                        angle,
                        out.as_mut_ptr().cast(),
                        note.as_mut_ptr(),
                        ptr::null_mut(),
                    )
                }
            }
            _ => return None,
        })
    }
    /// Generated dispatch, second half.
    fn call_f64_2b(
        name: &str,
        pol: i32,
        v: &[f64],
        u: &[f64],
        out: &mut [Measured<f64>],
        note: &mut [i32],
    ) -> Option<i32> {
        let _ = pol;
        let m = |i: usize| Measured {
            value: v[i],
            std_dev: u[i],
        };
        Some(match name {
            "film_reflectance" => {
                let ambient = m(0);
                let film = MeasuredLayer {
                    index: MeasuredComplex { re: m(1), im: m(2) },
                    thickness: m(3),
                };
                let substrate = MeasuredComplex { re: m(4), im: m(5) };
                let wavelength = m(6);
                let angle = m(7);
                // SAFETY: every pointer is valid for the extents of the export; detail is null.
                unsafe {
                    c::rm_thinfilm_film_reflectance_u(
                        pol,
                        ambient,
                        ptr::from_ref(&film),
                        ptr::from_ref(&substrate),
                        wavelength,
                        angle,
                        out.as_mut_ptr(),
                        note.as_mut_ptr(),
                        ptr::null_mut(),
                    )
                }
            }
            "film_transmittance" => {
                let ambient = m(0);
                let film = MeasuredLayer {
                    index: MeasuredComplex { re: m(1), im: m(2) },
                    thickness: m(3),
                };
                let substrate = MeasuredComplex { re: m(4), im: m(5) };
                let wavelength = m(6);
                let angle = m(7);
                // SAFETY: every pointer is valid for the extents of the export; detail is null.
                unsafe {
                    c::rm_thinfilm_film_transmittance_u(
                        pol,
                        ambient,
                        ptr::from_ref(&film),
                        ptr::from_ref(&substrate),
                        wavelength,
                        angle,
                        out.as_mut_ptr(),
                        note.as_mut_ptr(),
                        ptr::null_mut(),
                    )
                }
            }
            _ => return None,
        })
    }
    /// Generated dispatch, part 3.
    fn call_f64_3(
        name: &str,
        pol: i32,
        v: &[f64],
        u: &[f64],
        out: &mut [Measured<f64>],
        note: &mut [i32],
    ) -> Option<i32> {
        let _ = pol;
        let m = |i: usize| Measured {
            value: v[i],
            std_dev: u[i],
        };
        Some(match name {
            "internal_transmittance" => {
                let layer = MeasuredLayer {
                    index: MeasuredComplex { re: m(0), im: m(1) },
                    thickness: m(2),
                };
                let tangential_index = m(3);
                let wavelength = m(4);
                // SAFETY: every pointer is valid for the extents of the export; detail is null.
                unsafe {
                    c::rm_thinfilm_internal_transmittance_u(
                        ptr::from_ref(&layer),
                        tangential_index,
                        wavelength,
                        out.as_mut_ptr(),
                        note.as_mut_ptr(),
                        ptr::null_mut(),
                    )
                }
            }
            "cascade_reflectance" => {
                let front_reflectance = m(0);
                let front_transmittance = m(1);
                let front_reflectance_back = m(2);
                let front_transmittance_back = m(3);
                let back_reflectance = m(4);
                let internal = m(5);
                // SAFETY: every pointer is valid for the extents of the export; detail is null.
                unsafe {
                    c::rm_thinfilm_cascade_reflectance_u(
                        front_reflectance,
                        front_transmittance,
                        front_reflectance_back,
                        front_transmittance_back,
                        back_reflectance,
                        internal,
                        out.as_mut_ptr(),
                        note.as_mut_ptr(),
                        ptr::null_mut(),
                    )
                }
            }
            _ => return None,
        })
    }
    /// Generated dispatch, second half.
    fn call_f64_3b(
        name: &str,
        pol: i32,
        v: &[f64],
        u: &[f64],
        out: &mut [Measured<f64>],
        note: &mut [i32],
    ) -> Option<i32> {
        let _ = pol;
        let m = |i: usize| Measured {
            value: v[i],
            std_dev: u[i],
        };
        Some(match name {
            "cascade_transmittance" => {
                let front_transmittance = m(0);
                let front_reflectance_back = m(1);
                let back_reflectance = m(2);
                let back_transmittance = m(3);
                let internal = m(4);
                // SAFETY: every pointer is valid for the extents of the export; detail is null.
                unsafe {
                    c::rm_thinfilm_cascade_transmittance_u(
                        front_transmittance,
                        front_reflectance_back,
                        back_reflectance,
                        back_transmittance,
                        internal,
                        out.as_mut_ptr(),
                        note.as_mut_ptr(),
                        ptr::null_mut(),
                    )
                }
            }
            "slab_reflectance" => {
                let ambient = m(0);
                let slab = MeasuredLayer {
                    index: MeasuredComplex { re: m(1), im: m(2) },
                    thickness: m(3),
                };
                let exit = m(4);
                let wavelength = m(5);
                let angle = m(6);
                // SAFETY: every pointer is valid for the extents of the export; detail is null.
                unsafe {
                    c::rm_thinfilm_slab_reflectance_u(
                        pol,
                        ambient,
                        ptr::from_ref(&slab),
                        exit,
                        wavelength,
                        angle,
                        out.as_mut_ptr(),
                        note.as_mut_ptr(),
                        ptr::null_mut(),
                    )
                }
            }
            _ => return None,
        })
    }
    /// Generated dispatch, part 4.
    fn call_f64_4(
        name: &str,
        pol: i32,
        v: &[f64],
        u: &[f64],
        out: &mut [Measured<f64>],
        note: &mut [i32],
    ) -> Option<i32> {
        let _ = pol;
        let m = |i: usize| Measured {
            value: v[i],
            std_dev: u[i],
        };
        Some(match name {
            "slab_transmittance" => {
                let ambient = m(0);
                let slab = MeasuredLayer {
                    index: MeasuredComplex { re: m(1), im: m(2) },
                    thickness: m(3),
                };
                let exit = m(4);
                let wavelength = m(5);
                let angle = m(6);
                // SAFETY: every pointer is valid for the extents of the export; detail is null.
                unsafe {
                    c::rm_thinfilm_slab_transmittance_u(
                        pol,
                        ambient,
                        ptr::from_ref(&slab),
                        exit,
                        wavelength,
                        angle,
                        out.as_mut_ptr(),
                        note.as_mut_ptr(),
                        ptr::null_mut(),
                    )
                }
            }
            "pseudo_dielectric" => {
                let r_p = MeasuredComplex { re: m(0), im: m(1) };
                let r_s = MeasuredComplex { re: m(2), im: m(3) };
                let ambient = m(4);
                let angle = m(5);
                // SAFETY: every pointer is valid for the extents of the export; detail is null.
                unsafe {
                    c::rm_thinfilm_pseudo_dielectric_u(
                        ptr::from_ref(&r_p),
                        ptr::from_ref(&r_s),
                        ambient,
                        angle,
                        out.as_mut_ptr().cast(),
                        note.as_mut_ptr(),
                        ptr::null_mut(),
                    )
                }
            }
            _ => return None,
        })
    }
    /// Generated dispatch, second half.
    fn call_f64_4b(
        name: &str,
        pol: i32,
        v: &[f64],
        u: &[f64],
        out: &mut [Measured<f64>],
        note: &mut [i32],
    ) -> Option<i32> {
        let _ = pol;
        let m = |i: usize| Measured {
            value: v[i],
            std_dev: u[i],
        };
        Some(match name {
            "quarter_wave_thickness" => {
                let index = m(0);
                let wavelength = m(1);
                let tangential_index = m(2);
                // SAFETY: every pointer is valid for the extents of the export; detail is null.
                unsafe {
                    c::rm_thinfilm_quarter_wave_thickness_u(
                        index,
                        wavelength,
                        tangential_index,
                        out.as_mut_ptr(),
                        note.as_mut_ptr(),
                        ptr::null_mut(),
                    )
                }
            }
            "bragg_reflectance" => {
                let high = m(0);
                let low = m(1);
                let ambient = m(2);
                let substrate = m(3);
                // SAFETY: every pointer is valid for the extents of the export; detail is null.
                unsafe {
                    c::rm_thinfilm_bragg_reflectance_u(
                        high,
                        low,
                        4,
                        ambient,
                        substrate,
                        out.as_mut_ptr(),
                        note.as_mut_ptr(),
                        ptr::null_mut(),
                    )
                }
            }
            _ => return None,
        })
    }
    /// Generated dispatch, part 5.
    fn call_f64_5(
        name: &str,
        pol: i32,
        v: &[f64],
        u: &[f64],
        out: &mut [Measured<f64>],
        note: &mut [i32],
    ) -> Option<i32> {
        let _ = pol;
        let m = |i: usize| Measured {
            value: v[i],
            std_dev: u[i],
        };
        Some(match name {
            "bragg_bandwidth" => {
                let high = m(0);
                let low = m(1);
                // SAFETY: every pointer is valid for the extents of the export; detail is null.
                unsafe {
                    c::rm_thinfilm_bragg_bandwidth_u(
                        high,
                        low,
                        out.as_mut_ptr(),
                        note.as_mut_ptr(),
                        ptr::null_mut(),
                    )
                }
            }
            "ellipsometric_angles" => {
                let r_p = MeasuredComplex { re: m(0), im: m(1) };
                let r_s = MeasuredComplex { re: m(2), im: m(3) };
                // SAFETY: every pointer is valid for the extents of the export; detail is null.
                unsafe {
                    c::rm_thinfilm_ellipsometric_angles_u(
                        ptr::from_ref(&r_p),
                        ptr::from_ref(&r_s),
                        out.as_mut_ptr(),
                        note.as_mut_ptr(),
                        ptr::null_mut(),
                    )
                }
            }
            "rough_reflection" => {
                let incident = MeasuredComplex { re: m(0), im: m(1) };
                let transmitted = MeasuredComplex { re: m(2), im: m(3) };
                let tangential_index = m(4);
                let wavelength = m(5);
                let roughness = m(6);
                // SAFETY: every pointer is valid for the extents of the export; detail is null.
                unsafe {
                    c::rm_thinfilm_rough_reflection_u(
                        pol,
                        ptr::from_ref(&incident),
                        ptr::from_ref(&transmitted),
                        tangential_index,
                        wavelength,
                        roughness,
                        out.as_mut_ptr().cast(),
                        note.as_mut_ptr(),
                        ptr::null_mut(),
                    )
                }
            }
            "debye_waller_reflection" => {
                let incident = MeasuredComplex { re: m(0), im: m(1) };
                let transmitted = MeasuredComplex { re: m(2), im: m(3) };
                let tangential_index = m(4);
                let wavelength = m(5);
                let roughness = m(6);
                // SAFETY: every pointer is valid for the extents of the export; detail is null.
                unsafe {
                    c::rm_thinfilm_debye_waller_reflection_u(
                        pol,
                        ptr::from_ref(&incident),
                        ptr::from_ref(&transmitted),
                        tangential_index,
                        wavelength,
                        roughness,
                        out.as_mut_ptr().cast(),
                        note.as_mut_ptr(),
                        ptr::null_mut(),
                    )
                }
            }
            _ => return None,
        })
    }
    /// Generated dispatch, part 6.
    fn call_f64_6(
        name: &str,
        pol: i32,
        v: &[f64],
        u: &[f64],
        out: &mut [Measured<f64>],
        note: &mut [i32],
    ) -> Option<i32> {
        let _ = pol;
        let m = |i: usize| Measured {
            value: v[i],
            std_dev: u[i],
        };
        Some(match name {
            "rough_transmission" => {
                let incident = MeasuredComplex { re: m(0), im: m(1) };
                let transmitted = MeasuredComplex { re: m(2), im: m(3) };
                let tangential_index = m(4);
                let wavelength = m(5);
                let roughness = m(6);
                // SAFETY: every pointer is valid for the extents of the export; detail is null.
                unsafe {
                    c::rm_thinfilm_rough_transmission_u(
                        pol,
                        ptr::from_ref(&incident),
                        ptr::from_ref(&transmitted),
                        tangential_index,
                        wavelength,
                        roughness,
                        out.as_mut_ptr().cast(),
                        note.as_mut_ptr(),
                        ptr::null_mut(),
                    )
                }
            }
            "rough_interface_reflectance" => {
                let incident = MeasuredComplex { re: m(0), im: m(1) };
                let transmitted = MeasuredComplex { re: m(2), im: m(3) };
                let tangential_index = m(4);
                let wavelength = m(5);
                let roughness = m(6);
                // SAFETY: every pointer is valid for the extents of the export; detail is null.
                unsafe {
                    c::rm_thinfilm_rough_interface_reflectance_u(
                        pol,
                        ptr::from_ref(&incident),
                        ptr::from_ref(&transmitted),
                        tangential_index,
                        wavelength,
                        roughness,
                        out.as_mut_ptr(),
                        note.as_mut_ptr(),
                        ptr::null_mut(),
                    )
                }
            }
            _ => return None,
        })
    }
    /// Generated dispatch, second half.
    fn call_f64_6b(
        name: &str,
        pol: i32,
        v: &[f64],
        u: &[f64],
        out: &mut [Measured<f64>],
        note: &mut [i32],
    ) -> Option<i32> {
        let _ = pol;
        let m = |i: usize| Measured {
            value: v[i],
            std_dev: u[i],
        };
        Some(match name {
            "film_phase_thickness" => {
                let ambient = m(0);
                let film = MeasuredLayer {
                    index: MeasuredComplex { re: m(1), im: m(2) },
                    thickness: m(3),
                };
                let wavelength = m(4);
                let angle = m(5);
                // SAFETY: every pointer is valid for the extents of the export; detail is null.
                unsafe {
                    c::rm_thinfilm_film_phase_thickness_u(
                        ambient,
                        ptr::from_ref(&film),
                        wavelength,
                        angle,
                        out.as_mut_ptr().cast(),
                        note.as_mut_ptr(),
                        ptr::null_mut(),
                    )
                }
            }
            "film_extremum_wavelength" => {
                let ambient = m(0);
                let film_index = m(1);
                let thickness = m(2);
                let angle = m(3);
                // SAFETY: every pointer is valid for the extents of the export; detail is null.
                unsafe {
                    c::rm_thinfilm_film_extremum_wavelength_u(
                        ambient,
                        film_index,
                        thickness,
                        angle,
                        4.0,
                        out.as_mut_ptr(),
                        note.as_mut_ptr(),
                        ptr::null_mut(),
                    )
                }
            }
            _ => return None,
        })
    }
    /// Generated dispatch, part 7.
    fn call_f64_7(
        name: &str,
        pol: i32,
        v: &[f64],
        u: &[f64],
        out: &mut [Measured<f64>],
        note: &mut [i32],
    ) -> Option<i32> {
        let _ = pol;
        let m = |i: usize| Measured {
            value: v[i],
            std_dev: u[i],
        };
        Some(match name {
            "film_thickness_from_fringes" => {
                let ambient = m(0);
                let film_index = m(1);
                let angle = m(2);
                let wavelength_1 = m(3);
                let wavelength_2 = m(4);
                // SAFETY: every pointer is valid for the extents of the export; detail is null.
                unsafe {
                    c::rm_thinfilm_film_thickness_from_fringes_u(
                        ambient,
                        film_index,
                        angle,
                        wavelength_1,
                        wavelength_2,
                        out.as_mut_ptr(),
                        note.as_mut_ptr(),
                        ptr::null_mut(),
                    )
                }
            }
            "ideal_ar_index" => {
                let ambient = m(0);
                let substrate = m(1);
                // SAFETY: every pointer is valid for the extents of the export; detail is null.
                unsafe {
                    c::rm_thinfilm_ideal_ar_index_u(
                        ambient,
                        substrate,
                        out.as_mut_ptr(),
                        note.as_mut_ptr(),
                        ptr::null_mut(),
                    )
                }
            }
            "quarter_wave_ar_reflectance" => {
                let ambient = m(0);
                let film = m(1);
                let substrate = m(2);
                // SAFETY: every pointer is valid for the extents of the export; detail is null.
                unsafe {
                    c::rm_thinfilm_quarter_wave_ar_reflectance_u(
                        ambient,
                        film,
                        substrate,
                        out.as_mut_ptr(),
                        note.as_mut_ptr(),
                        ptr::null_mut(),
                    )
                }
            }
            "v_coat_thicknesses" => {
                let ambient = m(0);
                let outer = m(1);
                let inner = m(2);
                let substrate = m(3);
                let wavelength = m(4);
                // SAFETY: every pointer is valid for the extents of the export; detail is null.
                unsafe {
                    c::rm_thinfilm_v_coat_thicknesses_u(
                        ambient,
                        outer,
                        inner,
                        substrate,
                        wavelength,
                        out.as_mut_ptr(),
                        note.as_mut_ptr(),
                        ptr::null_mut(),
                    )
                }
            }
            _ => return None,
        })
    }
    /// Generated dispatch, part 8.
    fn call_f64_8(
        name: &str,
        pol: i32,
        v: &[f64],
        u: &[f64],
        out: &mut [Measured<f64>],
        note: &mut [i32],
    ) -> Option<i32> {
        let _ = pol;
        let m = |i: usize| Measured {
            value: v[i],
            std_dev: u[i],
        };
        Some(match name {
            "rho_from_angles" => {
                let psi = m(0);
                let delta = m(1);
                // SAFETY: every pointer is valid for the extents of the export; detail is null.
                unsafe {
                    c::rm_thinfilm_rho_from_angles_u(
                        psi,
                        delta,
                        out.as_mut_ptr().cast(),
                        note.as_mut_ptr(),
                        ptr::null_mut(),
                    )
                }
            }
            "ellipsometric_nsc" => {
                let psi = m(0);
                let delta = m(1);
                // SAFETY: every pointer is valid for the extents of the export; detail is null.
                unsafe {
                    c::rm_thinfilm_ellipsometric_nsc_u(
                        psi,
                        delta,
                        out.as_mut_ptr(),
                        note.as_mut_ptr(),
                        ptr::null_mut(),
                    )
                }
            }
            "pseudo_dielectric_from_angles" => {
                let psi = m(0);
                let delta = m(1);
                let ambient = m(2);
                let angle = m(3);
                // SAFETY: every pointer is valid for the extents of the export; detail is null.
                unsafe {
                    c::rm_thinfilm_pseudo_dielectric_from_angles_u(
                        psi,
                        delta,
                        ambient,
                        angle,
                        out.as_mut_ptr().cast(),
                        note.as_mut_ptr(),
                        ptr::null_mut(),
                    )
                }
            }
            "tir_phase_shifts" => {
                let incident = m(0);
                let transmitted = m(1);
                let angle = m(2);
                // SAFETY: every pointer is valid for the extents of the export; detail is null.
                unsafe {
                    c::rm_thinfilm_tir_phase_shifts_u(
                        incident,
                        transmitted,
                        angle,
                        out.as_mut_ptr(),
                        note.as_mut_ptr(),
                        ptr::null_mut(),
                    )
                }
            }
            _ => return None,
        })
    }
    /// Generated dispatch, part 9.
    fn call_f64_9(
        name: &str,
        pol: i32,
        v: &[f64],
        u: &[f64],
        out: &mut [Measured<f64>],
        note: &mut [i32],
    ) -> Option<i32> {
        let _ = pol;
        let m = |i: usize| Measured {
            value: v[i],
            std_dev: u[i],
        };
        Some(match name {
            "tir_phase_difference" => {
                let incident = m(0);
                let transmitted = m(1);
                let angle = m(2);
                // SAFETY: every pointer is valid for the extents of the export; detail is null.
                unsafe {
                    c::rm_thinfilm_tir_phase_difference_u(
                        incident,
                        transmitted,
                        angle,
                        out.as_mut_ptr(),
                        note.as_mut_ptr(),
                        ptr::null_mut(),
                    )
                }
            }
            "penetration_depth" => {
                let incident = m(0);
                let transmitted = m(1);
                let angle = m(2);
                let wavelength = m(3);
                // SAFETY: every pointer is valid for the extents of the export; detail is null.
                unsafe {
                    c::rm_thinfilm_penetration_depth_u(
                        incident,
                        transmitted,
                        angle,
                        wavelength,
                        out.as_mut_ptr(),
                        note.as_mut_ptr(),
                        ptr::null_mut(),
                    )
                }
            }
            _ => return None,
        })
    }
    /// Dispatch one reference function by name through its measured export.
    fn call_f64(
        name: &str,
        pol: i32,
        v: &[f64],
        u: &[f64],
        out: &mut [Measured<f64>],
        note: &mut [i32],
    ) -> Option<i32> {
        call_f64_0(name, pol, v, u, out, note)
            .or_else(|| call_f64_1(name, pol, v, u, out, note))
            .or_else(|| call_f64_2(name, pol, v, u, out, note))
            .or_else(|| call_f64_2b(name, pol, v, u, out, note))
            .or_else(|| call_f64_3(name, pol, v, u, out, note))
            .or_else(|| call_f64_3b(name, pol, v, u, out, note))
            .or_else(|| call_f64_4(name, pol, v, u, out, note))
            .or_else(|| call_f64_4b(name, pol, v, u, out, note))
            .or_else(|| call_f64_5(name, pol, v, u, out, note))
            .or_else(|| call_f64_6(name, pol, v, u, out, note))
            .or_else(|| call_f64_6b(name, pol, v, u, out, note))
            .or_else(|| call_f64_7(name, pol, v, u, out, note))
            .or_else(|| call_f64_8(name, pol, v, u, out, note))
            .or_else(|| call_f64_9(name, pol, v, u, out, note))
    }
    /// Generated dispatch, part 0.
    fn call_f32_0(
        name: &str,
        pol: i32,
        v: &[f32],
        u: &[f32],
        out: &mut [Measured<f32>],
        note: &mut [i32],
    ) -> Option<i32> {
        let _ = pol;
        let m = |i: usize| Measured {
            value: v[i],
            std_dev: u[i],
        };
        Some(match name {
            "brewster_angle" => {
                let incident = m(0);
                let transmitted = m(1);
                // SAFETY: every pointer is valid for the extents of the export; detail is null.
                unsafe {
                    c::rm_thinfilm_brewster_angle_f32_u(
                        incident,
                        transmitted,
                        out.as_mut_ptr(),
                        note.as_mut_ptr(),
                        ptr::null_mut(),
                    )
                }
            }
            "critical_angle" => {
                let incident = m(0);
                let transmitted = m(1);
                // SAFETY: every pointer is valid for the extents of the export; detail is null.
                unsafe {
                    c::rm_thinfilm_critical_angle_f32_u(
                        incident,
                        transmitted,
                        out.as_mut_ptr(),
                        note.as_mut_ptr(),
                        ptr::null_mut(),
                    )
                }
            }
            "refraction_angle" => {
                let incident = m(0);
                let transmitted = m(1);
                let angle = m(2);
                // SAFETY: every pointer is valid for the extents of the export; detail is null.
                unsafe {
                    c::rm_thinfilm_refraction_angle_f32_u(
                        incident,
                        transmitted,
                        angle,
                        out.as_mut_ptr(),
                        note.as_mut_ptr(),
                        ptr::null_mut(),
                    )
                }
            }
            "normal_index" => {
                let index = MeasuredComplex { re: m(0), im: m(1) };
                let tangential_index = m(2);
                // SAFETY: every pointer is valid for the extents of the export; detail is null.
                unsafe {
                    c::rm_thinfilm_normal_index_f32_u(
                        ptr::from_ref(&index),
                        tangential_index,
                        out.as_mut_ptr().cast(),
                        note.as_mut_ptr(),
                        ptr::null_mut(),
                    )
                }
            }
            _ => return None,
        })
    }
    /// Generated dispatch, part 1.
    fn call_f32_1(
        name: &str,
        pol: i32,
        v: &[f32],
        u: &[f32],
        out: &mut [Measured<f32>],
        note: &mut [i32],
    ) -> Option<i32> {
        let _ = pol;
        let m = |i: usize| Measured {
            value: v[i],
            std_dev: u[i],
        };
        Some(match name {
            "fresnel_reflection" => {
                let incident = MeasuredComplex { re: m(0), im: m(1) };
                let transmitted = MeasuredComplex { re: m(2), im: m(3) };
                let tangential_index = m(4);
                // SAFETY: every pointer is valid for the extents of the export; detail is null.
                unsafe {
                    c::rm_thinfilm_fresnel_reflection_f32_u(
                        pol,
                        ptr::from_ref(&incident),
                        ptr::from_ref(&transmitted),
                        tangential_index,
                        out.as_mut_ptr().cast(),
                        note.as_mut_ptr(),
                        ptr::null_mut(),
                    )
                }
            }
            "fresnel_transmission" => {
                let incident = MeasuredComplex { re: m(0), im: m(1) };
                let transmitted = MeasuredComplex { re: m(2), im: m(3) };
                let tangential_index = m(4);
                // SAFETY: every pointer is valid for the extents of the export; detail is null.
                unsafe {
                    c::rm_thinfilm_fresnel_transmission_f32_u(
                        pol,
                        ptr::from_ref(&incident),
                        ptr::from_ref(&transmitted),
                        tangential_index,
                        out.as_mut_ptr().cast(),
                        note.as_mut_ptr(),
                        ptr::null_mut(),
                    )
                }
            }
            "interface_reflectance" => {
                let incident = MeasuredComplex { re: m(0), im: m(1) };
                let transmitted = MeasuredComplex { re: m(2), im: m(3) };
                let tangential_index = m(4);
                // SAFETY: every pointer is valid for the extents of the export; detail is null.
                unsafe {
                    c::rm_thinfilm_interface_reflectance_f32_u(
                        pol,
                        ptr::from_ref(&incident),
                        ptr::from_ref(&transmitted),
                        tangential_index,
                        out.as_mut_ptr(),
                        note.as_mut_ptr(),
                        ptr::null_mut(),
                    )
                }
            }
            "interface_transmittance" => {
                let incident = MeasuredComplex { re: m(0), im: m(1) };
                let transmitted = MeasuredComplex { re: m(2), im: m(3) };
                let tangential_index = m(4);
                // SAFETY: every pointer is valid for the extents of the export; detail is null.
                unsafe {
                    c::rm_thinfilm_interface_transmittance_f32_u(
                        pol,
                        ptr::from_ref(&incident),
                        ptr::from_ref(&transmitted),
                        tangential_index,
                        out.as_mut_ptr(),
                        note.as_mut_ptr(),
                        ptr::null_mut(),
                    )
                }
            }
            _ => return None,
        })
    }
    /// Generated dispatch, part 2.
    fn call_f32_2(
        name: &str,
        pol: i32,
        v: &[f32],
        u: &[f32],
        out: &mut [Measured<f32>],
        note: &mut [i32],
    ) -> Option<i32> {
        let _ = pol;
        let m = |i: usize| Measured {
            value: v[i],
            std_dev: u[i],
        };
        Some(match name {
            "film_reflection" => {
                let ambient = m(0);
                let film = MeasuredLayer {
                    index: MeasuredComplex { re: m(1), im: m(2) },
                    thickness: m(3),
                };
                let substrate = MeasuredComplex { re: m(4), im: m(5) };
                let wavelength = m(6);
                let angle = m(7);
                // SAFETY: every pointer is valid for the extents of the export; detail is null.
                unsafe {
                    c::rm_thinfilm_film_reflection_f32_u(
                        pol,
                        ambient,
                        ptr::from_ref(&film),
                        ptr::from_ref(&substrate),
                        wavelength,
                        angle,
                        out.as_mut_ptr().cast(),
                        note.as_mut_ptr(),
                        ptr::null_mut(),
                    )
                }
            }
            "film_transmission" => {
                let ambient = m(0);
                let film = MeasuredLayer {
                    index: MeasuredComplex { re: m(1), im: m(2) },
                    thickness: m(3),
                };
                let substrate = MeasuredComplex { re: m(4), im: m(5) };
                let wavelength = m(6);
                let angle = m(7);
                // SAFETY: every pointer is valid for the extents of the export; detail is null.
                unsafe {
                    c::rm_thinfilm_film_transmission_f32_u(
                        pol,
                        ambient,
                        ptr::from_ref(&film),
                        ptr::from_ref(&substrate),
                        wavelength,
                        angle,
                        out.as_mut_ptr().cast(),
                        note.as_mut_ptr(),
                        ptr::null_mut(),
                    )
                }
            }
            _ => return None,
        })
    }
    /// Generated dispatch, second half.
    fn call_f32_2b(
        name: &str,
        pol: i32,
        v: &[f32],
        u: &[f32],
        out: &mut [Measured<f32>],
        note: &mut [i32],
    ) -> Option<i32> {
        let _ = pol;
        let m = |i: usize| Measured {
            value: v[i],
            std_dev: u[i],
        };
        Some(match name {
            "film_reflectance" => {
                let ambient = m(0);
                let film = MeasuredLayer {
                    index: MeasuredComplex { re: m(1), im: m(2) },
                    thickness: m(3),
                };
                let substrate = MeasuredComplex { re: m(4), im: m(5) };
                let wavelength = m(6);
                let angle = m(7);
                // SAFETY: every pointer is valid for the extents of the export; detail is null.
                unsafe {
                    c::rm_thinfilm_film_reflectance_f32_u(
                        pol,
                        ambient,
                        ptr::from_ref(&film),
                        ptr::from_ref(&substrate),
                        wavelength,
                        angle,
                        out.as_mut_ptr(),
                        note.as_mut_ptr(),
                        ptr::null_mut(),
                    )
                }
            }
            "film_transmittance" => {
                let ambient = m(0);
                let film = MeasuredLayer {
                    index: MeasuredComplex { re: m(1), im: m(2) },
                    thickness: m(3),
                };
                let substrate = MeasuredComplex { re: m(4), im: m(5) };
                let wavelength = m(6);
                let angle = m(7);
                // SAFETY: every pointer is valid for the extents of the export; detail is null.
                unsafe {
                    c::rm_thinfilm_film_transmittance_f32_u(
                        pol,
                        ambient,
                        ptr::from_ref(&film),
                        ptr::from_ref(&substrate),
                        wavelength,
                        angle,
                        out.as_mut_ptr(),
                        note.as_mut_ptr(),
                        ptr::null_mut(),
                    )
                }
            }
            _ => return None,
        })
    }
    /// Generated dispatch, part 3.
    fn call_f32_3(
        name: &str,
        pol: i32,
        v: &[f32],
        u: &[f32],
        out: &mut [Measured<f32>],
        note: &mut [i32],
    ) -> Option<i32> {
        let _ = pol;
        let m = |i: usize| Measured {
            value: v[i],
            std_dev: u[i],
        };
        Some(match name {
            "internal_transmittance" => {
                let layer = MeasuredLayer {
                    index: MeasuredComplex { re: m(0), im: m(1) },
                    thickness: m(2),
                };
                let tangential_index = m(3);
                let wavelength = m(4);
                // SAFETY: every pointer is valid for the extents of the export; detail is null.
                unsafe {
                    c::rm_thinfilm_internal_transmittance_f32_u(
                        ptr::from_ref(&layer),
                        tangential_index,
                        wavelength,
                        out.as_mut_ptr(),
                        note.as_mut_ptr(),
                        ptr::null_mut(),
                    )
                }
            }
            "cascade_reflectance" => {
                let front_reflectance = m(0);
                let front_transmittance = m(1);
                let front_reflectance_back = m(2);
                let front_transmittance_back = m(3);
                let back_reflectance = m(4);
                let internal = m(5);
                // SAFETY: every pointer is valid for the extents of the export; detail is null.
                unsafe {
                    c::rm_thinfilm_cascade_reflectance_f32_u(
                        front_reflectance,
                        front_transmittance,
                        front_reflectance_back,
                        front_transmittance_back,
                        back_reflectance,
                        internal,
                        out.as_mut_ptr(),
                        note.as_mut_ptr(),
                        ptr::null_mut(),
                    )
                }
            }
            _ => return None,
        })
    }
    /// Generated dispatch, second half.
    fn call_f32_3b(
        name: &str,
        pol: i32,
        v: &[f32],
        u: &[f32],
        out: &mut [Measured<f32>],
        note: &mut [i32],
    ) -> Option<i32> {
        let _ = pol;
        let m = |i: usize| Measured {
            value: v[i],
            std_dev: u[i],
        };
        Some(match name {
            "cascade_transmittance" => {
                let front_transmittance = m(0);
                let front_reflectance_back = m(1);
                let back_reflectance = m(2);
                let back_transmittance = m(3);
                let internal = m(4);
                // SAFETY: every pointer is valid for the extents of the export; detail is null.
                unsafe {
                    c::rm_thinfilm_cascade_transmittance_f32_u(
                        front_transmittance,
                        front_reflectance_back,
                        back_reflectance,
                        back_transmittance,
                        internal,
                        out.as_mut_ptr(),
                        note.as_mut_ptr(),
                        ptr::null_mut(),
                    )
                }
            }
            "slab_reflectance" => {
                let ambient = m(0);
                let slab = MeasuredLayer {
                    index: MeasuredComplex { re: m(1), im: m(2) },
                    thickness: m(3),
                };
                let exit = m(4);
                let wavelength = m(5);
                let angle = m(6);
                // SAFETY: every pointer is valid for the extents of the export; detail is null.
                unsafe {
                    c::rm_thinfilm_slab_reflectance_f32_u(
                        pol,
                        ambient,
                        ptr::from_ref(&slab),
                        exit,
                        wavelength,
                        angle,
                        out.as_mut_ptr(),
                        note.as_mut_ptr(),
                        ptr::null_mut(),
                    )
                }
            }
            _ => return None,
        })
    }
    /// Generated dispatch, part 4.
    fn call_f32_4(
        name: &str,
        pol: i32,
        v: &[f32],
        u: &[f32],
        out: &mut [Measured<f32>],
        note: &mut [i32],
    ) -> Option<i32> {
        let _ = pol;
        let m = |i: usize| Measured {
            value: v[i],
            std_dev: u[i],
        };
        Some(match name {
            "slab_transmittance" => {
                let ambient = m(0);
                let slab = MeasuredLayer {
                    index: MeasuredComplex { re: m(1), im: m(2) },
                    thickness: m(3),
                };
                let exit = m(4);
                let wavelength = m(5);
                let angle = m(6);
                // SAFETY: every pointer is valid for the extents of the export; detail is null.
                unsafe {
                    c::rm_thinfilm_slab_transmittance_f32_u(
                        pol,
                        ambient,
                        ptr::from_ref(&slab),
                        exit,
                        wavelength,
                        angle,
                        out.as_mut_ptr(),
                        note.as_mut_ptr(),
                        ptr::null_mut(),
                    )
                }
            }
            "pseudo_dielectric" => {
                let r_p = MeasuredComplex { re: m(0), im: m(1) };
                let r_s = MeasuredComplex { re: m(2), im: m(3) };
                let ambient = m(4);
                let angle = m(5);
                // SAFETY: every pointer is valid for the extents of the export; detail is null.
                unsafe {
                    c::rm_thinfilm_pseudo_dielectric_f32_u(
                        ptr::from_ref(&r_p),
                        ptr::from_ref(&r_s),
                        ambient,
                        angle,
                        out.as_mut_ptr().cast(),
                        note.as_mut_ptr(),
                        ptr::null_mut(),
                    )
                }
            }
            _ => return None,
        })
    }
    /// Generated dispatch, second half.
    fn call_f32_4b(
        name: &str,
        pol: i32,
        v: &[f32],
        u: &[f32],
        out: &mut [Measured<f32>],
        note: &mut [i32],
    ) -> Option<i32> {
        let _ = pol;
        let m = |i: usize| Measured {
            value: v[i],
            std_dev: u[i],
        };
        Some(match name {
            "quarter_wave_thickness" => {
                let index = m(0);
                let wavelength = m(1);
                let tangential_index = m(2);
                // SAFETY: every pointer is valid for the extents of the export; detail is null.
                unsafe {
                    c::rm_thinfilm_quarter_wave_thickness_f32_u(
                        index,
                        wavelength,
                        tangential_index,
                        out.as_mut_ptr(),
                        note.as_mut_ptr(),
                        ptr::null_mut(),
                    )
                }
            }
            "bragg_reflectance" => {
                let high = m(0);
                let low = m(1);
                let ambient = m(2);
                let substrate = m(3);
                // SAFETY: every pointer is valid for the extents of the export; detail is null.
                unsafe {
                    c::rm_thinfilm_bragg_reflectance_f32_u(
                        high,
                        low,
                        4,
                        ambient,
                        substrate,
                        out.as_mut_ptr(),
                        note.as_mut_ptr(),
                        ptr::null_mut(),
                    )
                }
            }
            _ => return None,
        })
    }
    /// Generated dispatch, part 5.
    fn call_f32_5(
        name: &str,
        pol: i32,
        v: &[f32],
        u: &[f32],
        out: &mut [Measured<f32>],
        note: &mut [i32],
    ) -> Option<i32> {
        let _ = pol;
        let m = |i: usize| Measured {
            value: v[i],
            std_dev: u[i],
        };
        Some(match name {
            "bragg_bandwidth" => {
                let high = m(0);
                let low = m(1);
                // SAFETY: every pointer is valid for the extents of the export; detail is null.
                unsafe {
                    c::rm_thinfilm_bragg_bandwidth_f32_u(
                        high,
                        low,
                        out.as_mut_ptr(),
                        note.as_mut_ptr(),
                        ptr::null_mut(),
                    )
                }
            }
            "ellipsometric_angles" => {
                let r_p = MeasuredComplex { re: m(0), im: m(1) };
                let r_s = MeasuredComplex { re: m(2), im: m(3) };
                // SAFETY: every pointer is valid for the extents of the export; detail is null.
                unsafe {
                    c::rm_thinfilm_ellipsometric_angles_f32_u(
                        ptr::from_ref(&r_p),
                        ptr::from_ref(&r_s),
                        out.as_mut_ptr(),
                        note.as_mut_ptr(),
                        ptr::null_mut(),
                    )
                }
            }
            "rough_reflection" => {
                let incident = MeasuredComplex { re: m(0), im: m(1) };
                let transmitted = MeasuredComplex { re: m(2), im: m(3) };
                let tangential_index = m(4);
                let wavelength = m(5);
                let roughness = m(6);
                // SAFETY: every pointer is valid for the extents of the export; detail is null.
                unsafe {
                    c::rm_thinfilm_rough_reflection_f32_u(
                        pol,
                        ptr::from_ref(&incident),
                        ptr::from_ref(&transmitted),
                        tangential_index,
                        wavelength,
                        roughness,
                        out.as_mut_ptr().cast(),
                        note.as_mut_ptr(),
                        ptr::null_mut(),
                    )
                }
            }
            "debye_waller_reflection" => {
                let incident = MeasuredComplex { re: m(0), im: m(1) };
                let transmitted = MeasuredComplex { re: m(2), im: m(3) };
                let tangential_index = m(4);
                let wavelength = m(5);
                let roughness = m(6);
                // SAFETY: every pointer is valid for the extents of the export; detail is null.
                unsafe {
                    c::rm_thinfilm_debye_waller_reflection_f32_u(
                        pol,
                        ptr::from_ref(&incident),
                        ptr::from_ref(&transmitted),
                        tangential_index,
                        wavelength,
                        roughness,
                        out.as_mut_ptr().cast(),
                        note.as_mut_ptr(),
                        ptr::null_mut(),
                    )
                }
            }
            _ => return None,
        })
    }
    /// Generated dispatch, part 6.
    fn call_f32_6(
        name: &str,
        pol: i32,
        v: &[f32],
        u: &[f32],
        out: &mut [Measured<f32>],
        note: &mut [i32],
    ) -> Option<i32> {
        let _ = pol;
        let m = |i: usize| Measured {
            value: v[i],
            std_dev: u[i],
        };
        Some(match name {
            "rough_transmission" => {
                let incident = MeasuredComplex { re: m(0), im: m(1) };
                let transmitted = MeasuredComplex { re: m(2), im: m(3) };
                let tangential_index = m(4);
                let wavelength = m(5);
                let roughness = m(6);
                // SAFETY: every pointer is valid for the extents of the export; detail is null.
                unsafe {
                    c::rm_thinfilm_rough_transmission_f32_u(
                        pol,
                        ptr::from_ref(&incident),
                        ptr::from_ref(&transmitted),
                        tangential_index,
                        wavelength,
                        roughness,
                        out.as_mut_ptr().cast(),
                        note.as_mut_ptr(),
                        ptr::null_mut(),
                    )
                }
            }
            "rough_interface_reflectance" => {
                let incident = MeasuredComplex { re: m(0), im: m(1) };
                let transmitted = MeasuredComplex { re: m(2), im: m(3) };
                let tangential_index = m(4);
                let wavelength = m(5);
                let roughness = m(6);
                // SAFETY: every pointer is valid for the extents of the export; detail is null.
                unsafe {
                    c::rm_thinfilm_rough_interface_reflectance_f32_u(
                        pol,
                        ptr::from_ref(&incident),
                        ptr::from_ref(&transmitted),
                        tangential_index,
                        wavelength,
                        roughness,
                        out.as_mut_ptr(),
                        note.as_mut_ptr(),
                        ptr::null_mut(),
                    )
                }
            }
            _ => return None,
        })
    }
    /// Generated dispatch, second half.
    fn call_f32_6b(
        name: &str,
        pol: i32,
        v: &[f32],
        u: &[f32],
        out: &mut [Measured<f32>],
        note: &mut [i32],
    ) -> Option<i32> {
        let _ = pol;
        let m = |i: usize| Measured {
            value: v[i],
            std_dev: u[i],
        };
        Some(match name {
            "film_phase_thickness" => {
                let ambient = m(0);
                let film = MeasuredLayer {
                    index: MeasuredComplex { re: m(1), im: m(2) },
                    thickness: m(3),
                };
                let wavelength = m(4);
                let angle = m(5);
                // SAFETY: every pointer is valid for the extents of the export; detail is null.
                unsafe {
                    c::rm_thinfilm_film_phase_thickness_f32_u(
                        ambient,
                        ptr::from_ref(&film),
                        wavelength,
                        angle,
                        out.as_mut_ptr().cast(),
                        note.as_mut_ptr(),
                        ptr::null_mut(),
                    )
                }
            }
            "film_extremum_wavelength" => {
                let ambient = m(0);
                let film_index = m(1);
                let thickness = m(2);
                let angle = m(3);
                // SAFETY: every pointer is valid for the extents of the export; detail is null.
                unsafe {
                    c::rm_thinfilm_film_extremum_wavelength_f32_u(
                        ambient,
                        film_index,
                        thickness,
                        angle,
                        4.0,
                        out.as_mut_ptr(),
                        note.as_mut_ptr(),
                        ptr::null_mut(),
                    )
                }
            }
            _ => return None,
        })
    }
    /// Generated dispatch, part 7.
    fn call_f32_7(
        name: &str,
        pol: i32,
        v: &[f32],
        u: &[f32],
        out: &mut [Measured<f32>],
        note: &mut [i32],
    ) -> Option<i32> {
        let _ = pol;
        let m = |i: usize| Measured {
            value: v[i],
            std_dev: u[i],
        };
        Some(match name {
            "film_thickness_from_fringes" => {
                let ambient = m(0);
                let film_index = m(1);
                let angle = m(2);
                let wavelength_1 = m(3);
                let wavelength_2 = m(4);
                // SAFETY: every pointer is valid for the extents of the export; detail is null.
                unsafe {
                    c::rm_thinfilm_film_thickness_from_fringes_f32_u(
                        ambient,
                        film_index,
                        angle,
                        wavelength_1,
                        wavelength_2,
                        out.as_mut_ptr(),
                        note.as_mut_ptr(),
                        ptr::null_mut(),
                    )
                }
            }
            "ideal_ar_index" => {
                let ambient = m(0);
                let substrate = m(1);
                // SAFETY: every pointer is valid for the extents of the export; detail is null.
                unsafe {
                    c::rm_thinfilm_ideal_ar_index_f32_u(
                        ambient,
                        substrate,
                        out.as_mut_ptr(),
                        note.as_mut_ptr(),
                        ptr::null_mut(),
                    )
                }
            }
            "quarter_wave_ar_reflectance" => {
                let ambient = m(0);
                let film = m(1);
                let substrate = m(2);
                // SAFETY: every pointer is valid for the extents of the export; detail is null.
                unsafe {
                    c::rm_thinfilm_quarter_wave_ar_reflectance_f32_u(
                        ambient,
                        film,
                        substrate,
                        out.as_mut_ptr(),
                        note.as_mut_ptr(),
                        ptr::null_mut(),
                    )
                }
            }
            "v_coat_thicknesses" => {
                let ambient = m(0);
                let outer = m(1);
                let inner = m(2);
                let substrate = m(3);
                let wavelength = m(4);
                // SAFETY: every pointer is valid for the extents of the export; detail is null.
                unsafe {
                    c::rm_thinfilm_v_coat_thicknesses_f32_u(
                        ambient,
                        outer,
                        inner,
                        substrate,
                        wavelength,
                        out.as_mut_ptr(),
                        note.as_mut_ptr(),
                        ptr::null_mut(),
                    )
                }
            }
            _ => return None,
        })
    }
    /// Generated dispatch, part 8.
    fn call_f32_8(
        name: &str,
        pol: i32,
        v: &[f32],
        u: &[f32],
        out: &mut [Measured<f32>],
        note: &mut [i32],
    ) -> Option<i32> {
        let _ = pol;
        let m = |i: usize| Measured {
            value: v[i],
            std_dev: u[i],
        };
        Some(match name {
            "rho_from_angles" => {
                let psi = m(0);
                let delta = m(1);
                // SAFETY: every pointer is valid for the extents of the export; detail is null.
                unsafe {
                    c::rm_thinfilm_rho_from_angles_f32_u(
                        psi,
                        delta,
                        out.as_mut_ptr().cast(),
                        note.as_mut_ptr(),
                        ptr::null_mut(),
                    )
                }
            }
            "ellipsometric_nsc" => {
                let psi = m(0);
                let delta = m(1);
                // SAFETY: every pointer is valid for the extents of the export; detail is null.
                unsafe {
                    c::rm_thinfilm_ellipsometric_nsc_f32_u(
                        psi,
                        delta,
                        out.as_mut_ptr(),
                        note.as_mut_ptr(),
                        ptr::null_mut(),
                    )
                }
            }
            "pseudo_dielectric_from_angles" => {
                let psi = m(0);
                let delta = m(1);
                let ambient = m(2);
                let angle = m(3);
                // SAFETY: every pointer is valid for the extents of the export; detail is null.
                unsafe {
                    c::rm_thinfilm_pseudo_dielectric_from_angles_f32_u(
                        psi,
                        delta,
                        ambient,
                        angle,
                        out.as_mut_ptr().cast(),
                        note.as_mut_ptr(),
                        ptr::null_mut(),
                    )
                }
            }
            "tir_phase_shifts" => {
                let incident = m(0);
                let transmitted = m(1);
                let angle = m(2);
                // SAFETY: every pointer is valid for the extents of the export; detail is null.
                unsafe {
                    c::rm_thinfilm_tir_phase_shifts_f32_u(
                        incident,
                        transmitted,
                        angle,
                        out.as_mut_ptr(),
                        note.as_mut_ptr(),
                        ptr::null_mut(),
                    )
                }
            }
            _ => return None,
        })
    }
    /// Generated dispatch, part 9.
    fn call_f32_9(
        name: &str,
        pol: i32,
        v: &[f32],
        u: &[f32],
        out: &mut [Measured<f32>],
        note: &mut [i32],
    ) -> Option<i32> {
        let _ = pol;
        let m = |i: usize| Measured {
            value: v[i],
            std_dev: u[i],
        };
        Some(match name {
            "tir_phase_difference" => {
                let incident = m(0);
                let transmitted = m(1);
                let angle = m(2);
                // SAFETY: every pointer is valid for the extents of the export; detail is null.
                unsafe {
                    c::rm_thinfilm_tir_phase_difference_f32_u(
                        incident,
                        transmitted,
                        angle,
                        out.as_mut_ptr(),
                        note.as_mut_ptr(),
                        ptr::null_mut(),
                    )
                }
            }
            "penetration_depth" => {
                let incident = m(0);
                let transmitted = m(1);
                let angle = m(2);
                let wavelength = m(3);
                // SAFETY: every pointer is valid for the extents of the export; detail is null.
                unsafe {
                    c::rm_thinfilm_penetration_depth_f32_u(
                        incident,
                        transmitted,
                        angle,
                        wavelength,
                        out.as_mut_ptr(),
                        note.as_mut_ptr(),
                        ptr::null_mut(),
                    )
                }
            }
            _ => return None,
        })
    }
    /// Dispatch one reference function by name through its measured export.
    fn call_f32(
        name: &str,
        pol: i32,
        v: &[f32],
        u: &[f32],
        out: &mut [Measured<f32>],
        note: &mut [i32],
    ) -> Option<i32> {
        call_f32_0(name, pol, v, u, out, note)
            .or_else(|| call_f32_1(name, pol, v, u, out, note))
            .or_else(|| call_f32_2(name, pol, v, u, out, note))
            .or_else(|| call_f32_2b(name, pol, v, u, out, note))
            .or_else(|| call_f32_3(name, pol, v, u, out, note))
            .or_else(|| call_f32_3b(name, pol, v, u, out, note))
            .or_else(|| call_f32_4(name, pol, v, u, out, note))
            .or_else(|| call_f32_4b(name, pol, v, u, out, note))
            .or_else(|| call_f32_5(name, pol, v, u, out, note))
            .or_else(|| call_f32_6(name, pol, v, u, out, note))
            .or_else(|| call_f32_6b(name, pol, v, u, out, note))
            .or_else(|| call_f32_7(name, pol, v, u, out, note))
            .or_else(|| call_f32_8(name, pol, v, u, out, note))
            .or_else(|| call_f32_9(name, pol, v, u, out, note))
    }
    const OUT_LEN: &[(&str, usize)] = &[
        ("brewster_angle", 1),
        ("critical_angle", 1),
        ("refraction_angle", 1),
        ("normal_index", 2),
        ("fresnel_reflection", 2),
        ("fresnel_transmission", 2),
        ("interface_reflectance", 1),
        ("interface_transmittance", 1),
        ("film_reflection", 2),
        ("film_transmission", 2),
        ("film_reflectance", 1),
        ("film_transmittance", 1),
        ("internal_transmittance", 1),
        ("cascade_reflectance", 1),
        ("cascade_transmittance", 1),
        ("slab_reflectance", 1),
        ("slab_transmittance", 1),
        ("pseudo_dielectric", 2),
        ("quarter_wave_thickness", 1),
        ("bragg_reflectance", 1),
        ("bragg_bandwidth", 1),
        ("ellipsometric_angles", 2),
        ("rough_reflection", 2),
        ("debye_waller_reflection", 2),
        ("rough_transmission", 2),
        ("rough_interface_reflectance", 1),
        ("film_phase_thickness", 2),
        ("film_extremum_wavelength", 1),
        ("film_thickness_from_fringes", 1),
        ("ideal_ar_index", 1),
        ("quarter_wave_ar_reflectance", 1),
        ("v_coat_thicknesses", 2),
        ("rho_from_angles", 2),
        ("ellipsometric_nsc", 3),
        ("pseudo_dielectric_from_angles", 2),
        ("tir_phase_shifts", 2),
        ("tir_phase_difference", 1),
        ("penetration_depth", 1),
    ];
}
