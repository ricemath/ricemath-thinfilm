//! Tests of a coherent multilayer stack: the replay of every fixture row with the routes O
//! and X, and the route P properties of the Airy recursion.

#[cfg(test)]
mod common;

use ricemath_thinfilm::stack::{
    stack_absorptance, stack_reflectance, stack_reflection, stack_transmission, stack_transmittance,
};
use ricemath_thinfilm::{
    fresnel_reflection, fresnel_transmission, interface_reflectance, interface_transmittance,
    Complex, Error, Float, Layer, Polarization,
};

/// One replay. Arguments, in signature order: ambient, spread-out layers, substrate,
/// wavelength, angle. A complex result contributes the part the variant names.
fn replay_part<T, F>(name: &str, function: F) -> (usize, usize)
where
    T: Float,
    F: Fn(Polarization, T, &[Layer<T>], Complex<T>, T, T) -> Result<Complex<T>, Error>,
{
    let report = common::replay::<T, _>(name, |variant, args| {
        let n = args.len();
        let layers = common::layers(&args[1..n - 4]);
        function(
            common::pol(variant),
            args[0],
            &layers,
            common::complex(&args[n - 4..n - 2]),
            args[n - 2],
            args[n - 1],
        )
        .map(|z| common::part(variant, z))
    });
    (report.rows, report.error_rows)
}

/// One replay of a real-valued stack function. The arguments are the same as [`replay_part`].
fn replay_value<T, F>(name: &str, function: F) -> (usize, usize)
where
    T: Float,
    F: Fn(Polarization, T, &[Layer<T>], Complex<T>, T, T) -> Result<T, Error>,
{
    let report = common::replay::<T, _>(name, |variant, args| {
        let n = args.len();
        let layers = common::layers(&args[1..n - 4]);
        function(
            common::pol(variant),
            args[0],
            &layers,
            common::complex(&args[n - 4..n - 2]),
            args[n - 2],
            args[n - 1],
        )
    });
    (report.rows, report.error_rows)
}

#[test]
fn replay_f64() {
    assert_eq!(
        replay_part::<f64, _>("stack_reflection", stack_reflection),
        (156, 20)
    );
    assert_eq!(
        replay_part::<f64, _>("stack_transmission", stack_transmission),
        (140, 20)
    );
    assert_eq!(
        replay_value::<f64, _>("stack_reflectance", stack_reflectance),
        (88, 20)
    );
    assert_eq!(
        replay_value::<f64, _>("stack_transmittance", stack_transmittance),
        (80, 20)
    );
    assert_eq!(
        replay_value::<f64, _>("stack_absorptance", stack_absorptance),
        (88, 20)
    );
}

#[test]
fn replay_f32() {
    assert_eq!(
        replay_part::<f32, _>("stack_reflection", stack_reflection),
        (156, 20)
    );
    assert_eq!(
        replay_part::<f32, _>("stack_transmission", stack_transmission),
        (140, 20)
    );
    assert_eq!(
        replay_value::<f32, _>("stack_reflectance", stack_reflectance),
        (88, 20)
    );
    assert_eq!(
        replay_value::<f32, _>("stack_transmittance", stack_transmittance),
        (72, 20)
    );
    assert_eq!(
        replay_value::<f32, _>("stack_absorptance", stack_absorptance),
        (56, 20)
    );
}

/// `|got - want| / max(|got|, |want|)`, or 0 when both are 0.
fn relative_error(got: f64, want: f64) -> f64 {
    let scale = got.abs().max(want.abs());
    if scale <= 0.0 {
        0.0
    } else {
        (got - want).abs() / scale
    }
}

/// Route P: an empty slice is the bare interface, within a relative `1e-14`.
#[test]
fn empty_slice_matches_the_interface() {
    for (ambient, substrate, angle) in [
        (1.0_f64, Complex::new(1.5, 0.0), 0.0),
        (1.0, Complex::new(1.5, 0.0), 0.7),
        (1.0, Complex::new(0.2, 3.5), 1.1),
        (1.33, Complex::new(1.8, 0.01), 0.4),
    ] {
        let tangential = ambient * Float::sin(angle);
        let incident = Complex::real(ambient);
        for polarization in [Polarization::S, Polarization::P] {
            let reflection =
                stack_reflection(polarization, ambient, &[], substrate, 550.0, angle).unwrap();
            let fresnel =
                fresnel_reflection(polarization, incident, substrate, tangential).unwrap();
            assert!(relative_error(reflection.re, fresnel.re) <= 1e-14);
            assert!(relative_error(reflection.im, fresnel.im) <= 1e-14);
            let transmission =
                stack_transmission(polarization, ambient, &[], substrate, 550.0, angle).unwrap();
            let fresnel_t =
                fresnel_transmission(polarization, incident, substrate, tangential).unwrap();
            assert!(relative_error(transmission.re, fresnel_t.re) <= 1e-14);
            assert!(relative_error(transmission.im, fresnel_t.im) <= 1e-14);
            let reflectance =
                stack_reflectance(polarization, ambient, &[], substrate, 550.0, angle).unwrap();
            let interface =
                interface_reflectance(polarization, incident, substrate, tangential).unwrap();
            assert!(relative_error(reflectance, interface) <= 1e-14);
            let transmittance =
                stack_transmittance(polarization, ambient, &[], substrate, 550.0, angle).unwrap();
            let interface_t =
                interface_transmittance(polarization, incident, substrate, tangential).unwrap();
            assert!(relative_error(transmittance, interface_t) <= 1e-14);
        }
    }
}

/// Route P: a layer of thickness 0 inserted anywhere changes `R` by at most `1e-14`.
#[test]
fn zero_thickness_does_not_change_reflectance() {
    let base = [
        Layer::new(Complex::new(1.7, 0.0), 80.0),
        Layer::new(Complex::new(1.45, 0.02), 40.0),
        Layer::new(Complex::new(2.1, 0.0), 25.0),
    ];
    let substrate = Complex::new(1.52, 0.0);
    let zero = Layer::new(Complex::new(1.9, 0.01), 0.0);
    for polarization in [Polarization::S, Polarization::P] {
        for angle in [0.0_f64, 0.6] {
            let original =
                stack_reflectance(polarization, 1.0, &base, substrate, 500.0, angle).unwrap();
            for at in 0..=base.len() {
                let mut layers = Vec::new();
                layers.extend_from_slice(&base[..at]);
                layers.push(zero);
                layers.extend_from_slice(&base[at..]);
                let changed =
                    stack_reflectance(polarization, 1.0, &layers, substrate, 500.0, angle)
                        .unwrap();
                assert!(
                    (changed - original).abs() <= 1e-14,
                    "{polarization:?} {angle} at {at}: {original} then {changed}"
                );
            }
        }
    }
}

/// Route P: ten lossless layers on glass give `A` within `1e-13` of 0 and `R + T = 1`.
#[test]
fn lossless_stack_conserves_energy() {
    let indices = [1.38, 1.46, 1.55, 1.7, 1.8, 1.9, 2.0, 2.05, 2.2, 2.3];
    let thicknesses = [30.0, 45.0, 60.0, 20.0, 80.0, 50.0, 40.0, 70.0, 25.0, 55.0];
    let layers: Vec<Layer<f64>> = indices
        .into_iter()
        .zip(thicknesses)
        .map(|(index, thickness)| Layer::new(Complex::new(index, 0.0), thickness))
        .collect();
    let glass = Complex::new(1.52, 0.0);
    for polarization in [Polarization::S, Polarization::P] {
        for angle in [0.0_f64, 0.5, 1.2] {
            let reflectance =
                stack_reflectance(polarization, 1.0, &layers, glass, 550.0, angle).unwrap();
            let transmittance =
                stack_transmittance(polarization, 1.0, &layers, glass, 550.0, angle).unwrap();
            let absorptance =
                stack_absorptance(polarization, 1.0, &layers, glass, 550.0, angle).unwrap();
            assert!(
                (absorptance - 0.0).abs() <= 1e-13,
                "{polarization:?} {angle} A={absorptance}"
            );
            assert!(
                (reflectance + transmittance - 1.0).abs() <= 1e-13,
                "{polarization:?} {angle} R+T={}",
                reflectance + transmittance
            );
        }
    }
}

/// Route P: a quarter-wave stack `(HL)^8` matches the closed form within `1e-12`.
#[test]
fn quarter_wave_stack_matches_the_closed_form() {
    let wavelength = 550.0_f64;
    let mut layers = Vec::new();
    for _ in 0..8 {
        layers.push(Layer::new(
            Complex::new(2.3, 0.0),
            wavelength / (4.0 * 2.3),
        ));
        layers.push(Layer::new(
            Complex::new(1.38, 0.0),
            wavelength / (4.0 * 1.38),
        ));
    }
    // y = (2.3/1.38)^16 * 1.52, R = ((1 - y)/(1 + y))^2.
    let y = (2.3_f64 / 1.38).powi(16) * 1.52;
    let want = ((1.0 - y) / (1.0 + y)).powi(2);
    let substrate = Complex::new(1.52, 0.0);
    for polarization in [Polarization::S, Polarization::P] {
        let reflectance =
            stack_reflectance(polarization, 1.0, &layers, substrate, wavelength, 0.0).unwrap();
        assert!(
            (reflectance - want).abs() <= 1e-12,
            "{polarization:?} {reflectance} {want}"
        );
    }
}

/// Route P: a negative thickness is `Error::InvalidInput` `"layers"`.
#[test]
fn negative_thickness_names_layers() {
    let layers = [
        Layer::new(Complex::new(1.4, 0.0), 10.0),
        Layer::new(Complex::new(1.6, 0.0), -1.0),
    ];
    let substrate = Complex::new(1.52, 0.0);
    assert!(matches!(
        stack_reflection(Polarization::S, 1.0, &layers, substrate, 550.0, 0.0),
        Err(Error::InvalidInput { name: "layers", .. })
    ));
    assert!(matches!(
        stack_transmission(Polarization::P, 1.0, &layers, substrate, 550.0, 0.2),
        Err(Error::InvalidInput { name: "layers", .. })
    ));
    assert!(matches!(
        stack_reflectance(Polarization::S, 1.0, &layers, substrate, 550.0, 0.0),
        Err(Error::InvalidInput { name: "layers", .. })
    ));
    assert!(matches!(
        stack_transmittance(Polarization::P, 1.0, &layers, substrate, 400.0, 0.4),
        Err(Error::InvalidInput { name: "layers", .. })
    ));
    assert!(matches!(
        stack_absorptance(Polarization::S, 1.5, &layers, substrate, 500.0, 0.1),
        Err(Error::InvalidInput { name: "layers", .. })
    ));
}

/// `|f32 / f64 - 1| < 1e-5` on the same decimal arguments.
fn agrees(got: f32, want: f64) {
    assert!(
        Float::abs(f64::from(got) / want - 1.0) < 1e-5,
        "{got} vs {want}"
    );
}

/// Route P: `f32` agrees with `f64` within a relative `1e-5`.
#[test]
fn f32_agrees_with_f64() {
    let layers64 = [
        Layer::new(Complex::new(2.25_f64, 0.5), 40.0),
        Layer::new(Complex::new(1.5, 0.0), 80.0),
    ];
    let layers32 = [
        Layer::new(Complex::new(2.25_f32, 0.5), 40.0),
        Layer::new(Complex::new(1.5, 0.0), 80.0),
    ];
    let substrate64 = Complex::new(1.5_f64, 0.25);
    let substrate32 = Complex::new(1.5_f32, 0.25);
    for polarization in [Polarization::S, Polarization::P] {
        let reflectance64 =
            stack_reflectance(polarization, 1.0, &layers64, substrate64, 500.0, 0.5).unwrap();
        let reflectance32 =
            stack_reflectance(polarization, 1.0, &layers32, substrate32, 500.0, 0.5).unwrap();
        agrees(reflectance32, reflectance64);
        let transmittance64 =
            stack_transmittance(polarization, 1.0, &layers64, substrate64, 500.0, 0.5).unwrap();
        let transmittance32 =
            stack_transmittance(polarization, 1.0, &layers32, substrate32, 500.0, 0.5).unwrap();
        agrees(transmittance32, transmittance64);
        let absorptance64 =
            stack_absorptance(polarization, 1.0, &layers64, substrate64, 500.0, 0.5).unwrap();
        let absorptance32 =
            stack_absorptance(polarization, 1.0, &layers32, substrate32, 500.0, 0.5).unwrap();
        agrees(absorptance32, absorptance64);
        assert!(absorptance64 > 0.01);
        let reflection64 =
            stack_reflection(polarization, 1.0, &layers64, substrate64, 500.0, 0.5).unwrap();
        let reflection32 =
            stack_reflection(polarization, 1.0, &layers32, substrate32, 500.0, 0.5).unwrap();
        agrees(reflection32.re, reflection64.re);
        agrees(reflection32.im, reflection64.im);
        let transmission64 =
            stack_transmission(polarization, 1.0, &layers64, substrate64, 500.0, 0.5).unwrap();
        let transmission32 =
            stack_transmission(polarization, 1.0, &layers32, substrate32, 500.0, 0.5).unwrap();
        agrees(transmission32.re, transmission64.re);
        agrees(transmission32.im, transmission64.im);
    }
}
