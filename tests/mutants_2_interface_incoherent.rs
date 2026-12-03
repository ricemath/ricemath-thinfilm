//! Boundary tests for the angle checks, the zero-flux and zero-denominator branches and the
//! zero-coefficient branch of the interface, incoherent, stack, ellipsometry and angle modules.
use core::f64::consts::FRAC_PI_2;
use ricemath_thinfilm::incoherent::{
    cascade_reflectance, cascade_transmittance, slab_reflectance,
};
use ricemath_thinfilm::{
    Complex, Error, Layer, Polarization, ellipsometric_angles, interface::interface_transmittance,
    pseudo_dielectric, refraction_angle, stack::stack_reflectance,
};

fn is_angle_error<T: core::fmt::Debug>(r: Result<T, Error>) -> bool {
    matches!(r, Err(Error::InvalidInput { name: "angle", .. }))
}

#[test]
fn angle_of_pi_over_two_is_rejected_everywhere() {
    let glass = Complex::new(1.5_f64, 0.0);
    let layer = Layer::new(glass, 100.0);
    assert!(is_angle_error(refraction_angle(1.0_f64, 1.5, FRAC_PI_2)));
    assert!(is_angle_error(slab_reflectance(
        Polarization::S,
        1.0_f64,
        layer,
        1.0,
        550.0,
        FRAC_PI_2
    )));
    assert!(is_angle_error(stack_reflectance(
        Polarization::S,
        1.0_f64,
        &[layer],
        glass,
        550.0,
        FRAC_PI_2
    )));
    assert!(is_angle_error(pseudo_dielectric(
        Complex::new(0.3_f64, 0.1),
        Complex::new(-0.4, 0.2),
        1.0,
        FRAC_PI_2
    )));
}

#[test]
fn zero_reflection_coefficient_gives_the_zero_reason() {
    let zero = Complex::new(0.0_f64, 0.0);
    let one = Complex::new(0.5_f64, -0.25);
    let want = Err(Error::NoValue {
        reason: "a reflection coefficient is 0",
    });
    assert_eq!(ellipsometric_angles(zero, one), want);
    assert_eq!(ellipsometric_angles(one, zero), want);
}

#[test]
fn evanescent_incident_wave_gives_no_flux_reason() {
    // xi equals the incident index exactly: q = 0, so the incident flux is 0.
    let r = interface_transmittance(
        Polarization::S,
        Complex::new(1.0_f64, 0.0),
        Complex::new(1.5, 0.0),
        1.0,
    );
    assert_eq!(
        r,
        Err(Error::NoValue {
            reason: "no energy flux in the incident medium"
        })
    );
}

#[test]
fn zero_cascade_denominator_gives_no_convergence_reason() {
    let want = Err(Error::NoValue {
        reason: "the reflection series does not converge",
    });
    // Rf' Rb a^2 = 1 exactly, so the denominator is exactly 0.
    assert_eq!(cascade_reflectance(0.5_f64, 0.5, 1.0, 0.0, 1.0, 1.0), want);
    assert_eq!(cascade_transmittance(0.5_f64, 1.0, 1.0, 0.0, 1.0), want);
}
