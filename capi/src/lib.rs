#[cfg(test)]
mod tests {
    use super::*;
    use core::{ffi::CStr, mem::{offset_of, size_of}, ptr};
    use ricemath_thinfilm::{angles, interface};

    macro_rules! call {
        ($f:ident($($a:expr),*)) => {{
            // SAFETY: test pointers refer to live, aligned values, or are null for rejection.
            unsafe { $f($($a),*) }
        }};
    }
    macro_rules! precision {
        ($test:ident, $t:ty, $normal:ident, $reflection:ident, $transmission:ident,
         $reflectance:ident, $transmittance:ident, $brewster:ident, $critical:ident, $refraction:ident) => {
            #[test]
            fn $test() -> Result<(), Error> {
                let air = RmThinfilmComplex { re: 1.0 as $t, im: 0.0 };
                let glass = RmThinfilmComplex { re: 1.5 as $t, im: 0.0 };
                let absorbing = RmThinfilmComplex { re: 1.5 as $t, im: 0.01 };
                let mut z = air;
                let mut v = 42.0 as $t;
                macro_rules! complex_bits {
                    ($f:ident($($a:expr),*), $expected:expr) => {{
                        assert_eq!(call!($f($($a),*, &raw mut z)), 0);
                        let expected = $expected?;
                        assert_eq!(z.re.to_bits(), expected.re.to_bits());
                        assert_eq!(z.im.to_bits(), expected.im.to_bits());
                    }};
                }
                macro_rules! scalar_bits {
                    ($f:ident($($a:expr),*), $expected:expr) => {{
                        assert_eq!(call!($f($($a),*, &raw mut v)), 0);
                        assert_eq!(v.to_bits(), $expected?.to_bits());
                    }};
                }
                complex_bits!($normal(&raw const absorbing, 0.5), interface::normal_index(absorbing.into(), 0.5));
                for (code, pol) in [(0, Polarization::S), (1, Polarization::P)] {
                    for xi in [0.0, 0.5] {
                        complex_bits!($reflection(code, &raw const air, &raw const glass, xi), interface::fresnel_reflection(pol, air.into(), glass.into(), xi));
                        complex_bits!($transmission(code, &raw const air, &raw const glass, xi), interface::fresnel_transmission(pol, air.into(), glass.into(), xi));
                        scalar_bits!($reflectance(code, &raw const air, &raw const glass, xi), interface::interface_reflectance(pol, air.into(), glass.into(), xi));
                        scalar_bits!($transmittance(code, &raw const air, &raw const glass, xi), interface::interface_transmittance(pol, air.into(), glass.into(), xi));
                    }
                }
                scalar_bits!($brewster(1.0, 1.5), angles::brewster_angle(1.0 as $t, 1.5));
                scalar_bits!($critical(1.5, 1.0), angles::critical_angle(1.5 as $t, 1.0));
                scalar_bits!($refraction(1.0, 1.5, 0.5), angles::refraction_angle(1.0 as $t, 1.5, 0.5));
                assert_eq!(call!($reflection(0, &raw const air, &raw const glass, 0.0, &raw mut z)), 0);
                let s = z;
                assert_eq!(call!($reflection(1, &raw const air, &raw const glass, 0.0, &raw mut z)), 0);
                assert_eq!(z.re.to_bits(), (-s.re).to_bits());
                assert_eq!(z.im.to_bits() & (<$t>::INFINITY.to_bits() * 2 + 1), s.im.to_bits() & (<$t>::INFINITY.to_bits() * 2 + 1));
                v = 42.0;
                assert_eq!(call!($critical(1.0, 1.5, &raw mut v)), 2);
                assert_eq!(v.to_bits(), (42.0 as $t).to_bits());
                let bad = RmThinfilmComplex { re: 0.0 as $t, im: 0.0 };
                z = glass;
                for (pol, ni, xi, status) in [(0, &raw const bad, 0.0, 513), (0, &raw const air, -1.0, 1025), (2, &raw const air, 0.0, 257), (0, ptr::null(), 0.0, 515)] {
                    assert_eq!(call!($reflection(pol, ni, &raw const glass, xi, &raw mut z)), status);
                    assert_eq!(z.re.to_bits(), glass.re.to_bits());
                    assert_eq!(z.im.to_bits(), glass.im.to_bits());
                }
                assert_eq!(call!($refraction(1.0, 1.5, 2.0, &raw mut v)), 769);
                assert_eq!(v.to_bits(), (42.0 as $t).to_bits());
                assert_eq!(call!($brewster(1.0, 1.5, ptr::null_mut())), 771);
                assert_eq!(call!($reflection(2, &raw const air, ptr::null(), 0.0, ptr::null_mut())), 771);
                let layer = RmThinfilmLayer { index: absorbing, thickness: 3.0 as $t };
                let roundtrip: RmThinfilmLayer<$t> = Layer::from(layer).into();
                assert_eq!(roundtrip.index.re.to_bits(), layer.index.re.to_bits());
                assert_eq!(roundtrip.index.im.to_bits(), layer.index.im.to_bits());
                assert_eq!(roundtrip.thickness.to_bits(), layer.thickness.to_bits());
                Ok(())
            }
        };
    }
    precision!(double, f64, rm_thinfilm_normal_index, rm_thinfilm_fresnel_reflection, rm_thinfilm_fresnel_transmission, rm_thinfilm_interface_reflectance, rm_thinfilm_interface_transmittance, rm_thinfilm_brewster_angle, rm_thinfilm_critical_angle, rm_thinfilm_refraction_angle);
    precision!(single, f32, rm_thinfilm_normal_index_f32, rm_thinfilm_fresnel_reflection_f32, rm_thinfilm_fresnel_transmission_f32, rm_thinfilm_interface_reflectance_f32, rm_thinfilm_interface_transmittance_f32, rm_thinfilm_brewster_angle_f32, rm_thinfilm_critical_angle_f32, rm_thinfilm_refraction_angle_f32);

    #[test]
    fn metadata_and_layout() {
        assert_eq!(error_code(&Error::NoValue { reason: "r" }, &[]), 2);
        assert_eq!(error_code(&Error::InvalidInput { name: "other", reason: "r" }, &["index"]), 1);
        assert_eq!(polarization(2), None);
        for (code, name) in [(0, c"ok"), (1, c"invalid_input"), (2, c"no_value"), (3, c"null_pointer"), (4, c"panic"), (5, c"unknown_error"), (513, c"invalid_input"), (99, c"unknown")] {
            assert_eq!(rm_thinfilm_error_kind(code), code & 255);
            // SAFETY: the function returns a static nul-terminated string.
            assert_eq!(unsafe { CStr::from_ptr(rm_thinfilm_error_kind_name(code)) }, name);
        }
        // SAFETY: the function returns a static nul-terminated string.
        assert_eq!(unsafe { CStr::from_ptr(rm_thinfilm_version()) }.to_bytes(), ricemath_thinfilm::VERSION.as_bytes());
        assert_eq!((size_of::<RmThinfilmComplex<f64>>(), offset_of!(RmThinfilmComplex<f64>, im)), (16, 8));
        assert_eq!((size_of::<RmThinfilmComplex<f32>>(), offset_of!(RmThinfilmComplex<f32>, im)), (8, 4));
        assert_eq!((size_of::<RmThinfilmLayer<f64>>(), offset_of!(RmThinfilmLayer<f64>, thickness)), (24, 16));
        assert_eq!((size_of::<RmThinfilmLayer<f32>>(), offset_of!(RmThinfilmLayer<f32>, thickness)), (12, 8));
    }
}
