//! Numbered WebAssembly calls over the Rust core.
#[cfg(test)]
mod tests {
    use super::*;
    macro_rules! case {
        ($module:ident::$name:ident, [$($flat:expr),*], ($($arg:expr),*)) => {{
            let number = FUNCTION_NAMES.iter().position(|s| s.to_bytes() == stringify!($name).as_bytes()).unwrap();
            let direct = core::$module::$name($($arg),*).unwrap();
            let mut expected = Vec::new();
            direct.write(&mut expected);
            let mut out = vec![99.0];
            call::<T>(u32::try_from(number).unwrap(), &[$($flat),*], &mut out).unwrap();
            assert_eq!(out.iter().map(|v| v.to_bits()).collect::<Vec<_>>(), expected.iter().map(|v| v.to_bits()).collect::<Vec<_>>());
        }};
    }
    fn cases<T: Float>() {
        let n = T::from_f64;
        case!(angles::brewster_angle, [1.51, 1.0], (n(1.51), n(1.0)));
        case!(angles::critical_angle, [1.51, 1.0], (n(1.51), n(1.0)));
        case!(angles::refraction_angle, [1.51, 1.0, 0.9], (n(1.51), n(1.0), n(0.9)));
        case!(angles::tir_phase_shifts, [1.51, 1.0, 0.9], (n(1.51), n(1.0), n(0.9)));
        case!(angles::tir_phase_difference, [1.51, 1.0, 0.9], (n(1.51), n(1.0), n(0.9)));
        case!(angles::penetration_depth, [1.51, 1.0, 0.9, 551.1], (n(1.51), n(1.0), n(0.9), n(551.1)));
        case!(color::tristimulus, [2.0, 0.4, 0.7, 2.0, 0.3, 0.6, 2.0, 0.4, 0.8, 0.2, 0.5], (&[n(0.4),n(0.7)], &[n(0.3),n(0.6)], &[n(0.4),n(0.8)], &[n(0.2),n(0.5)]));
        case!(color::chromaticity, [20.1, 30.2, 40.3], ([n(20.1),n(30.2),n(40.3)]));
        case!(color::cielab, [20.1, 30.2, 40.3, 95.1, 100.0, 108.9], ([n(20.1),n(30.2),n(40.3)], [n(95.1),n(100.0),n(108.9)]));
        case!(color::tristimulus, [2.0, 0.4, 0.7, 2.0, 0.3, 0.6, 2.0, 0.4, 0.8, 0.2, 0.5], (&[n(0.4),n(0.7)], &[n(0.3),n(0.6)], &[n(0.4),n(0.8)], &[n(0.2),n(0.5)]));
        case!(color::chromaticity, [20.1, 30.2, 40.3], ([n(20.1),n(30.2),n(40.3)]));
        case!(color::cielab, [20.1, 30.2, 40.3, 95.1, 100.0, 108.9], ([n(20.1),n(30.2),n(40.3)], [n(95.1),n(100.0),n(108.9)]));
        case!(color::xyz_from_cielab, [52.1, 12.2, -3.3, 95.1, 100.0, 108.9], ([n(52.1),n(12.2),n(-3.3)], [n(95.1),n(100.0),n(108.9)]));
        case!(color::cielch, [52.1, 12.2, -3.3], ([n(52.1),n(12.2),n(-3.3)]));
        case!(color::delta_e76, [52.1, 12.2, -3.3, 51.2, 14.1, 2.3], ([n(52.1),n(12.2),n(-3.3)], [n(51.2),n(14.1),n(2.3)]));
        case!(color::delta_e2000, [52.1, 12.2, -3.3, 51.2, 14.1, 2.3], ([n(52.1),n(12.2),n(-3.3)], [n(51.2),n(14.1),n(2.3)]));
        case!(interface::normal_index, [1.51, 0.02, 0.31], (Complex::new(n(1.51),n(0.02)), n(0.31)));
        case!(interface::fresnel_reflection, [1.0, 1.51, 0.01, 1.0, 0.01, 0.31], (Polarization::P, Complex::new(n(1.51),n(0.01)), Complex::new(n(1.0),n(0.01)), n(0.31)));
        case!(interface::fresnel_transmission, [1.0, 1.51, 0.01, 1.0, 0.01, 0.31], (Polarization::P, Complex::new(n(1.51),n(0.01)), Complex::new(n(1.0),n(0.01)), n(0.31)));
        case!(interface::interface_reflectance, [1.0, 1.51, 0.01, 1.0, 0.01, 0.31], (Polarization::P, Complex::new(n(1.51),n(0.01)), Complex::new(n(1.0),n(0.01)), n(0.31)));
        case!(interface::interface_transmittance, [1.0, 1.51, 0.01, 1.0, 0.01, 0.31], (Polarization::P, Complex::new(n(1.51),n(0.01)), Complex::new(n(1.0),n(0.01)), n(0.31)));
        case!(interface::rough_reflection, [1.0, 1.51, 0.01, 1.0, 0.01, 0.31, 551.1, 2.1], (Polarization::P, Complex::new(n(1.51),n(0.01)), Complex::new(n(1.0),n(0.01)), n(0.31), n(551.1), n(2.1)));
        case!(interface::debye_waller_reflection, [1.0, 1.51, 0.01, 1.0, 0.01, 0.31, 551.1, 2.1], (Polarization::P, Complex::new(n(1.51),n(0.01)), Complex::new(n(1.0),n(0.01)), n(0.31), n(551.1), n(2.1)));
        case!(interface::rough_transmission, [1.0, 1.51, 0.01, 1.0, 0.01, 0.31, 551.1, 2.1], (Polarization::P, Complex::new(n(1.51),n(0.01)), Complex::new(n(1.0),n(0.01)), n(0.31), n(551.1), n(2.1)));
        case!(interface::rough_interface_reflectance, [1.0, 1.51, 0.01, 1.0, 0.01, 0.31, 551.1, 2.1], (Polarization::P, Complex::new(n(1.51),n(0.01)), Complex::new(n(1.0),n(0.01)), n(0.31), n(551.1), n(2.1)));
        case!(film::film_reflection, [1.0, 1.01, 1.61, 0.02, 99.1, 1.52, 0.01, 551.1, 0.9], (Polarization::P, n(1.01), Layer::new(Complex::new(n(1.61),n(0.02)),n(99.1)), Complex::new(n(1.52),n(0.01)), n(551.1), n(0.9)));
        case!(film::film_transmission, [1.0, 1.01, 1.61, 0.02, 99.1, 1.52, 0.01, 551.1, 0.9], (Polarization::P, n(1.01), Layer::new(Complex::new(n(1.61),n(0.02)),n(99.1)), Complex::new(n(1.52),n(0.01)), n(551.1), n(0.9)));
        case!(film::film_reflectance, [1.0, 1.01, 1.61, 0.02, 99.1, 1.52, 0.01, 551.1, 0.9], (Polarization::P, n(1.01), Layer::new(Complex::new(n(1.61),n(0.02)),n(99.1)), Complex::new(n(1.52),n(0.01)), n(551.1), n(0.9)));
        case!(film::film_transmittance, [1.0, 1.01, 1.61, 0.02, 99.1, 1.52, 0.01, 551.1, 0.9], (Polarization::P, n(1.01), Layer::new(Complex::new(n(1.61),n(0.02)),n(99.1)), Complex::new(n(1.52),n(0.01)), n(551.1), n(0.9)));
        case!(film::film_reflection, [1.0, 1.01, 1.61, 0.02, 99.1, 1.52, 0.01, 551.1, 0.9], (Polarization::P, n(1.01), Layer::new(Complex::new(n(1.61),n(0.02)),n(99.1)), Complex::new(n(1.52),n(0.01)), n(551.1), n(0.9)));
        case!(film::film_transmission, [1.0, 1.01, 1.61, 0.02, 99.1, 1.52, 0.01, 551.1, 0.9], (Polarization::P, n(1.01), Layer::new(Complex::new(n(1.61),n(0.02)),n(99.1)), Complex::new(n(1.52),n(0.01)), n(551.1), n(0.9)));
        case!(film::film_reflectance, [1.0, 1.01, 1.61, 0.02, 99.1, 1.52, 0.01, 551.1, 0.9], (Polarization::P, n(1.01), Layer::new(Complex::new(n(1.61),n(0.02)),n(99.1)), Complex::new(n(1.52),n(0.01)), n(551.1), n(0.9)));
        case!(film::film_transmittance, [1.0, 1.01, 1.61, 0.02, 99.1, 1.52, 0.01, 551.1, 0.9], (Polarization::P, n(1.01), Layer::new(Complex::new(n(1.61),n(0.02)),n(99.1)), Complex::new(n(1.52),n(0.01)), n(551.1), n(0.9)));
        case!(film::film_phase_thickness, [1.01, 1.61, 0.02, 99.1, 551.1, 0.9], (n(1.01), Layer::new(Complex::new(n(1.61),n(0.02)),n(99.1)), n(551.1), n(0.9)));
        case!(film::film_extremum_wavelength, [1.01, 1.61, 99.1, 0.9, 2.0], (n(1.01), n(1.61), n(99.1), n(0.9), n(2.0)));
        case!(film::film_thickness_from_fringes, [1.01, 1.61, 0.9, 551.1, 451.2], (n(1.01), n(1.61), n(0.9), n(551.1), n(451.2)));
    }
    #[test] fn core_bits_f64() { cases::<f64>(); }
    #[test] fn core_bits_f32() { cases::<f32>(); }
}
