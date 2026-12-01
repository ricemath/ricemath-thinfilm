//! One film on a substrate: the Airy formula of the amplitude coefficients, the reflectance
//! and the transmittance, for `s` and `p` polarization at any angle and for absorbing films and
//! substrates.
//!
//! Status: planned. Row `SINGLE-FILM-AIRY-FORMULA` writes this module and its test file
//! `tests/film.rs`, and sets `status: implemented` in `spec/film.yaml`. Nothing else is in this
//! file yet.
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the input
//! rules, the citations and the routes):
//!
//! ```text
//! pub fn film_reflection<T: Float>(polarization: Polarization, ambient: T, film: Layer<T>, substrate: Complex<T>, wavelength: T, angle: T) -> Result<Complex<T>, Error>
//! pub fn film_transmission<T: Float>(polarization: Polarization, ambient: T, film: Layer<T>, substrate: Complex<T>, wavelength: T, angle: T) -> Result<Complex<T>, Error>
//! pub fn film_reflectance<T: Float>(polarization: Polarization, ambient: T, film: Layer<T>, substrate: Complex<T>, wavelength: T, angle: T) -> Result<T, Error>
//! pub fn film_transmittance<T: Float>(polarization: Polarization, ambient: T, film: Layer<T>, substrate: Complex<T>, wavelength: T, angle: T) -> Result<T, Error>
//! ```
//!
//! Model: the light comes from the lossless ambient medium (real index `ambient`) at the angle
//! of incidence `angle` (radians), passes the film (`Layer`: complex index and thickness) and
//! goes into the substrate (complex index, semi-infinite). The thickness and the wavelength (in
//! vacuum) are in the same length unit. Conventions of `crate::interface` (time factor
//! `exp(-i omega t)`, normal index `q`, the `p` convention). Airy formula:
//! `r = (r01 + r12 e^(2 i beta)) / (1 + r01 r12 e^(2 i beta))`,
//! `t = t01 t12 e^(i beta) / (1 + r01 r12 e^(2 i beta))`, `beta = 2 pi d q1 / lambda`;
//! `R = |r|^2`; `T = |t|^2 f_s / f_0` (the flux factors of `crate::interface`).
//!
//! Inputs, checked first in the order of the arguments (helpers of `crate::error`): `ambient`
//! finite and greater than 0 (`check_positive`); `film`: its index valid (`check_index`) and its
//! thickness finite and at least 0, else `Error::InvalidInput` `"film"`; `substrate` valid
//! (`check_index`); `wavelength` finite and greater than 0; `angle` finite with
//! `0 <= angle < T::PI * T::HALF`, else `Error::InvalidInput` `"angle"` (write this check in
//! this module). A result that is not finite gives `Error::NoValue`
//! (`crate::error::value`, `value_complex`); the transmittance gives `Error::NoValue` as
//! `crate::interface::power_transmittance` does.
//!
//! Method (keep the operation order: the tolerance factors of the fixture rows were measured
//! for it, `tools/oracle/mirror.py`). Use the crate-internal helpers `coefficients`, `q_of`
//! and `power_transmittance` of `crate::interface` and the operations of `Complex`:
//!
//! ```text
//! xi = ambient * angle.sin();  n0 = Complex::real(ambient)
//! (r01, t01) = coefficients(polarization, n0, film.index, xi)
//! (r12, t12) = coefficients(polarization, film.index, substrate, xi)
//! beta = q_of(film.index, xi).scale((T::PI * T::TWO) * (film.thickness / wavelength))
//! e1 = beta.cis();  e2 = e1 * e1
//! x = r12 * e2;  den = Complex::real(T::ONE) + r01 * x
//! r = (r01 + x) / den;  t = ((t01 * t12) * e1) / den
//! R = r.norm_sqr();  T = power_transmittance(polarization, t, n0, substrate, xi)
//! ```
//!
//! This form is stable for a thick absorbing film (`|e^(i beta)| <= 1`): the textbook
//! characteristic matrix holds `e^(-i beta)`, which overflows for a gold film of 100 um at
//! 550 nm (`f64`) and of 3 um (`f32`); the fixture has these rows.
