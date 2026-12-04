//! Tests that kill the layer-count and output-write mutants of the C library.
#[cfg(test)]
mod tests {
    use core::ptr;
    use ricemath_thinfilm::{Complex, Layer, Polarization};
    use ricemath_thinfilm_capi::{
        self as c, RmThinfilmComplex as CC, RmThinfilmErrorDetail as Detail, RmThinfilmLayer as CL,
    };

    fn layer(n: f64, k: f64, d: f64) -> CL<f64> {
        CL {
            index: CC { re: n, im: k },
            thickness: d,
        }
    }
    fn core_layers(v: &[CL<f64>]) -> Vec<Layer<f64>> {
        v.iter().map(|l| (*l).into()).collect()
    }
    fn detail() -> Detail {
        // SAFETY: the detail struct is plain data; all-zero bytes are a valid value.
        unsafe { core::mem::zeroed() }
    }
    const SUB: CC<f64> = CC { re: 1.5, im: 0.0 };
    const CSUB: Complex<f64> = Complex { re: 1.5, im: 0.0 };
    const MARK: f64 = -777.0;

    fn assert_too_many(code: i32, d: &Detail, found: u64) {
        assert_eq!(code, 1025);
        assert_eq!(d.code, 1025);
        assert_eq!(d.set & 3, 3, "expected and found bits");
        assert_eq!(d.expected, 64);
        assert_eq!(d.found, found);
    }

    #[test]
    fn stack_accepts_exactly_64_layers() {
        let v = vec![layer(1.4, 0.0, 0.1); 64];
        let mut out = MARK;
        let mut d = detail();
        // SAFETY: v holds 64 layers, SUB and out are valid, d is writable.
        let code = unsafe {
            c::rm_thinfilm_stack_reflectance(
                0,
                1.0,
                v.as_ptr(),
                64,
                &SUB,
                0.55,
                0.0,
                &raw mut out,
                &raw mut d,
            )
        };
        assert_eq!(code, 0);
        let want = ricemath_thinfilm::stack::stack_reflectance(
            Polarization::S,
            1.0,
            &core_layers(&v),
            CSUB,
            0.55,
            0.0,
        )
        .unwrap();
        assert_eq!(out.to_bits(), want.to_bits());
    }

    #[test]
    fn stack_rejects_65_layers_with_detail() {
        let v = vec![layer(1.4, 0.0, 0.1); 65];
        let mut out = MARK;
        let mut d = detail();
        // SAFETY: v holds 65 layers, SUB and out are valid, d is writable.
        let code = unsafe {
            c::rm_thinfilm_stack_reflectance(
                0,
                1.0,
                v.as_ptr(),
                65,
                &SUB,
                0.55,
                0.0,
                &raw mut out,
                &raw mut d,
            )
        };
        assert_too_many(code, &d, 65);
        assert_eq!(out.to_bits(), MARK.to_bits());
    }

    #[test]
    fn incoherent_bounds_of_layer_count() {
        for len in [0_usize, 1, 2, 63, 64] {
            let v = vec![layer(1.4, 0.0, 0.1); len.max(1)];
            let mut out = MARK;
            let mut d = detail();
            // SAFETY: v holds at least len layers, out is valid, d is writable.
            let code = unsafe {
                c::rm_thinfilm_incoherent_stack_reflectance(
                    0,
                    1.0,
                    v.as_ptr(),
                    len,
                    1.5,
                    0.55,
                    0.0,
                    &raw mut out,
                    &raw mut d,
                )
            };
            assert_eq!(code, 0, "len {len}");
            let want = ricemath_thinfilm::incoherent::incoherent_stack_reflectance(
                Polarization::S,
                1.0,
                &core_layers(&v[..len]),
                1.5,
                0.55,
                0.0,
            )
            .unwrap();
            assert_eq!(out.to_bits(), want.to_bits(), "len {len}");
            assert_ne!(out.to_bits(), MARK.to_bits());
        }
        for len in [65_usize, 66, 1000] {
            let v = vec![layer(1.4, 0.0, 0.1); len];
            let mut out = MARK;
            let mut d = detail();
            // SAFETY: v holds len layers, out is valid, d is writable.
            let code = unsafe {
                c::rm_thinfilm_incoherent_stack_reflectance(
                    0,
                    1.0,
                    v.as_ptr(),
                    len,
                    1.5,
                    0.55,
                    0.0,
                    &raw mut out,
                    &raw mut d,
                )
            };
            assert_too_many(code, &d, len as u64);
        }
    }

    #[test]
    fn layer_absorptances_write_each_layer() {
        let v = [layer(2.0, 0.2, 0.1), layer(1.7, 0.05, 0.2)];
        let mut out = [MARK; 2];
        let mut d = detail();
        // SAFETY: v holds 2 layers, out holds 2 values, d is writable.
        let code = unsafe {
            c::rm_thinfilm_stack_layer_absorptances(
                0,
                1.0,
                v.as_ptr(),
                2,
                &SUB,
                0.55,
                0.0,
                out.as_mut_ptr(),
                &raw mut d,
            )
        };
        assert_eq!(code, 0);
        let mut want = [0.0_f64; 2];
        ricemath_thinfilm::stack::stack_layer_absorptances(
            Polarization::S,
            1.0,
            &core_layers(&v),
            CSUB,
            0.55,
            0.0,
            &mut want,
        )
        .unwrap();
        for (o, w) in out.iter().zip(want) {
            assert_eq!(o.to_bits(), w.to_bits());
            assert_ne!(o.to_bits(), MARK.to_bits());
        }
    }

    #[test]
    fn ellipsometric_stack_writes_psi_and_delta() {
        let v = [layer(2.0, 0.0, 0.1)];
        let mut out = [MARK; 2];
        let mut d = detail();
        // SAFETY: v holds 1 layer, out holds 2 values, d is writable.
        let code = unsafe {
            c::rm_thinfilm_stack_ellipsometric_angles(
                1.0,
                v.as_ptr(),
                1,
                &SUB,
                0.55,
                1.0,
                out.as_mut_ptr(),
                &raw mut d,
            )
        };
        assert_eq!(code, 0);
        let want = ricemath_thinfilm::ellipsometry::stack_ellipsometric_angles(
            1.0,
            &core_layers(&v),
            CSUB,
            0.55,
            1.0,
        )
        .unwrap();
        assert_eq!(out[0].to_bits(), want[0].to_bits());
        assert_eq!(out[1].to_bits(), want[1].to_bits());
        let mut nul = detail();
        // SAFETY: null layers is rejected before any read; d is writable.
        let code = unsafe {
            c::rm_thinfilm_stack_ellipsometric_angles(
                1.0,
                ptr::null(),
                1,
                &SUB,
                0.55,
                1.0,
                out.as_mut_ptr(),
                &raw mut nul,
            )
        };
        assert_ne!(code, 0);
    }
}
