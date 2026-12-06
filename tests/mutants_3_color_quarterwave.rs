//! Tests for the mutants of `src/color.rs`, `src/quarterwave.rs`, `src/stack.rs`, `src/film.rs`,
//! `src/incoherent.rs` and `src/interface.rs` listed in `docs/mutants/3-color-quarterwave.md`.

use ricemath_thinfilm::film::film_extremum_wavelength;
use ricemath_thinfilm::quarterwave::quarter_wave_thickness;

#[test]
fn quarter_wave_thickness_is_exact_at_normal_incidence() {
    // c = sqrt((2 - 0)(2 + 0)) = 2 and d = 8 / (2 * 4) = 1, all exact in binary.
    let d = quarter_wave_thickness(2.0_f64, 8.0, 0.0).map(f64::to_bits);
    assert_eq!(d.ok(), Some(1.0_f64.to_bits()));
    // A tangential index equal to the index has no propagating wave.
    assert!(quarter_wave_thickness(2.0_f64, 8.0, 2.0).is_err());
}

#[test]
fn film_extremum_wavelength_is_exact_at_normal_incidence() {
    // q = 1.5, lambda = 4 n d / m = 4 * 1.5 * 2 / 3 = 4, exact in binary.
    let l = film_extremum_wavelength(1.0_f64, 1.5, 2.0, 0.0, 3.0).map(f64::to_bits);
    assert_eq!(l.ok(), Some(4.0_f64.to_bits()));
}
