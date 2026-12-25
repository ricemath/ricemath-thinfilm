//! One film on a substrate: the Airy formula of the amplitude coefficients, the reflectance
//! and the transmittance, for `s` and `p` polarization at any angle and for absorbing films and
//! substrates.
//!
//! Real indices below the critical angle make `R` monotonic in `cos 2 beta`, so the extrema of the
//! reflectance lie at `2 beta = m pi`; the film index has no dispersion. Functions
//! `film_phase_thickness`, `film_extremum_wavelength` and `film_thickness_from_fringes` are
//! reached by module path.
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

use crate::error::{
    check_index, check_non_negative, check_positive, invalid, no_value, value, value_complex,
};
use crate::interface::{coefficients, power_transmittance, q_of};
use crate::{Complex, Error, Float, Layer, Polarization};

fn amplitudes<T: Float>(
    polarization: Polarization,
    ambient: T,
    film: Layer<T>,
    substrate: Complex<T>,
    wavelength: T,
    angle: T,
) -> Result<(Complex<T>, Complex<T>), Error> {
    check_positive("ambient", ambient)?;
    check_index("film", film.index)?;
    check_non_negative("film", film.thickness)?;
    check_index("substrate", substrate)?;
    check_positive("wavelength", wavelength)?;
    if !angle.is_finite() || angle < T::ZERO || angle >= T::PI * T::HALF {
        return Err(invalid("angle", "must be finite and in [0, pi/2)"));
    }
    let xi = ambient * angle.sin();
    let n0 = Complex::real(ambient);
    let (r01, t01) = coefficients(polarization, n0, film.index, xi);
    let (r12, t12) = coefficients(polarization, film.index, substrate, xi);
    let beta = q_of(film.index, xi).scale((T::PI * T::TWO) * (film.thickness / wavelength));
    let e1 = beta.cis();
    let e2 = e1 * e1;
    let x = r12 * e2;
    let den = Complex::real(T::ONE) + r01 * x;
    Ok(((r01 + x) / den, ((t01 * t12) * e1) / den))
}

/// Tells you the size and phase of the reflected light wave from one film on a substrate. You need
/// it when you combine the phase with other results.
///
/// The Airy reflection amplitude `r = (r01 + r12 exp(2 i beta)) / den`, where
/// `den = 1 + r01 r12 exp(2 i beta)` and `beta = 2 pi d q1 / wavelength`.
///
/// # Usage
///
/// Compute the complex reflection amplitude `r` of one coherent film.
/// Use [`film_reflectance`] for the flux fraction, or a stack function for multiple layers.
/// `ambient` is a finite positive lossless index; film and substrate indices are
/// finite `n + i k` with `n > 0`, `k >= 0`, all dimensionless. Film thickness is finite
/// and nonnegative; vacuum `wavelength` is finite and positive in the same length unit.
/// `angle` is finite in `[0, pi/2)` radians from the normal; choose `S` or `P` polarization.
/// Do not mix thickness and wavelength units or confuse amplitude with flux.
/// Use the incoherent slab functions when interference is averaged out.
///
/// # Errors
///
/// [`Error::InvalidInput`] names the first invalid argument: `ambient` and `wavelength`
/// must be finite and positive; film and substrate indices have finite positive real
/// and nonnegative imaginary parts; film thickness is finite and nonnegative;
/// `angle` is finite in `[0, pi/2)`. [`Error::NoValue`] means a nonfinite result.
///
/// # Examples
///
/// ```
/// use ricemath_thinfilm::film_reflection;
/// use ricemath_thinfilm::{Complex, Layer, Polarization};
/// let r = film_reflection(Polarization::S, 1.0_f64,
///     Layer::new(Complex::real(1.0), 0.0), Complex::real(1.5), 550.0, 0.0).unwrap();
/// assert!((r.re + 0.2).abs() < 1e-15 && r.im.abs() < 1e-15);
/// ```
///
/// # See also
///
/// - [`film_reflectance`]: reflected flux fraction.
/// - [`film_transmission`]: transmitted amplitude.
/// - [`stack_reflection`](crate::stack_reflection): multiple coherent layers.
/// - [`slab_reflectance`](crate::slab_reflectance): incoherent bare slab.
///
/// # How it fits
///
/// The square of its size is [`film_reflectance`]. For more than one layer, use
/// [`stack_reflection`](crate::stack::stack_reflection), which gives the same value for one layer.
/// The two boundary coefficients come from
/// [`fresnel_reflection`](crate::interface::fresnel_reflection). The method is explained in
/// [Thin-film interference](https://en.wikipedia.org/wiki/Thin-film_interference).
///
/// # References
///
/// - Method: `docs/methods/film.md#film_reflection`.
/// - Born, M.; Wolf, E., Principles of Optics; locator: missing; read: none; role: formula.
/// - Gap: named source not read (read: none) and no full derivation.
pub fn film_reflection<T: Float>(
    polarization: Polarization,
    ambient: T,
    film: Layer<T>,
    substrate: Complex<T>,
    wavelength: T,
    angle: T,
) -> Result<Complex<T>, Error> {
    let (r, _) = amplitudes(polarization, ambient, film, substrate, wavelength, angle)?;
    value_complex(r)
}

/// Tells you the size and phase of the light wave that goes through one film into the substrate.
/// You need it when you combine the phase with other results.
///
/// The Airy transmission amplitude `t = t01 t12 exp(i beta) / den`, with `beta`
/// and `den` as in [`film_reflection`]. Thickness and vacuum wavelength share a
/// length unit; indices are dimensionless and the incidence angle is in radians.
///
/// # Usage
///
/// Compute the complex transmission amplitude `t` of one coherent film.
/// Use [`film_transmittance`] for the flux fraction, or a stack function for multiple layers.
/// `ambient` is a finite positive lossless index; film and substrate indices are
/// finite `n + i k` with `n > 0`, `k >= 0`, all dimensionless. Film thickness is finite
/// and nonnegative; vacuum `wavelength` is finite and positive in the same length unit.
/// `angle` is finite in `[0, pi/2)` radians from the normal; choose `S` or `P` polarization.
/// Do not mix thickness and wavelength units or confuse amplitude with flux.
/// Use the incoherent slab functions when interference is averaged out.
///
/// # Errors
///
/// [`Error::InvalidInput`] for the input rules of [`film_reflection`]: positive finite
/// ambient and wavelength, passive finite indices, nonnegative finite thickness,
/// and finite angle in `[0, pi/2)`. Checks follow argument order.
/// [`Error::NoValue`] when the amplitude is nonfinite.
///
/// # Examples
///
/// ```
/// use ricemath_thinfilm::film_transmission;
/// use ricemath_thinfilm::{Complex, Layer, Polarization};
/// let t = film_transmission(Polarization::S, 1.0_f64,
///     Layer::new(Complex::real(1.0), 0.0), Complex::real(1.5), 550.0, 0.0).unwrap();
/// assert!((t.re - 0.8).abs() < 1e-15 && t.im.abs() < 1e-15);
/// ```
///
/// # See also
///
/// - [`film_transmittance`]: transmitted flux fraction.
/// - [`film_reflection`]: reflected amplitude.
/// - [`stack_transmission`](crate::stack_transmission): multiple coherent layers.
///
/// # How it fits
///
/// The power share is [`film_transmittance`]. For more than one layer, use
/// [`stack_transmission`](crate::stack::stack_transmission). The reflected wave of the same film is
/// [`film_reflection`]. The method is explained in [Thin-film
/// interference](https://en.wikipedia.org/wiki/Thin-film_interference).
///
/// # References
///
/// - Method: `docs/methods/film.md#film_transmission`.
/// - Born, M.; Wolf, E., Principles of Optics; locator: missing; read: none; role: formula.
/// - Gap: named source not read (read: none) and no full derivation.
pub fn film_transmission<T: Float>(
    polarization: Polarization,
    ambient: T,
    film: Layer<T>,
    substrate: Complex<T>,
    wavelength: T,
    angle: T,
) -> Result<Complex<T>, Error> {
    let (_, t) = amplitudes(polarization, ambient, film, substrate, wavelength, angle)?;
    value_complex(t)
}

/// Tells you how much of the light one film reflects. You need it to design a mirror or an anti-
/// reflection coating.
///
/// The dimensionless film reflectance `R = |r|^2`, using [`film_reflection`].
/// Thickness and vacuum wavelength share a length unit; the angle is in radians.
///
/// # Usage
///
/// Compute the dimensionless reflected flux fraction `R` of one coherent film.
/// Use [`film_reflection`] for the complex amplitude, or a stack function for multiple layers.
/// `ambient` is a finite positive lossless index; film and substrate indices are
/// finite `n + i k` with `n > 0`, `k >= 0`, all dimensionless. Film thickness is finite
/// and nonnegative; vacuum `wavelength` is finite and positive in the same length unit.
/// `angle` is finite in `[0, pi/2)` radians from the normal; choose `S` or `P` polarization.
/// Do not mix thickness and wavelength units or confuse amplitude with flux.
/// Use the incoherent slab functions when interference is averaged out.
///
/// # Errors
///
/// [`Error::InvalidInput`] for the input rules of [`film_reflection`]: positive finite
/// ambient and wavelength, passive finite indices, nonnegative finite thickness,
/// and finite angle in `[0, pi/2)`. Checks follow argument order.
/// [`Error::NoValue`] when the result is nonfinite.
///
/// # Examples
///
/// ```
/// use ricemath_thinfilm::film_reflectance;
/// use ricemath_thinfilm::{Complex, Layer, Polarization};
/// let r = film_reflectance(Polarization::S, 1.0_f64,
///     Layer::new(Complex::real(1.0), 0.0), Complex::real(1.5), 550.0, 0.0).unwrap();
/// assert!((r - 0.04).abs() < 1e-15);
/// ```
///
/// # See also
///
/// - [`film_reflection`]: complex reflected amplitude.
/// - [`film_transmittance`]: transmitted flux fraction.
/// - [`stack_reflectance`](crate::stack_reflectance): multiple coherent layers.
/// - [`slab_reflectance`](crate::slab_reflectance): incoherent bare slab.
///
/// # How it fits
///
/// This is [`film_reflection`] squared in size. For a coating with more than one layer, use
/// [`stack_reflectance`](crate::stack::stack_reflectance). Use
/// [`quarter_wave_thickness`](crate::quarterwave::quarter_wave_thickness) to find a good first
/// thickness. The method is explained in [Anti-reflective
/// coating](https://en.wikipedia.org/wiki/Anti-reflective_coating).
///
/// # References
///
/// - Method: `docs/methods/film.md#film_reflectance`.
/// - Born, M.; Wolf, E., Principles of Optics; locator: missing; read: none; role: formula.
/// - Gap: named source not read (read: none) and no full derivation.
pub fn film_reflectance<T: Float>(
    polarization: Polarization,
    ambient: T,
    film: Layer<T>,
    substrate: Complex<T>,
    wavelength: T,
    angle: T,
) -> Result<T, Error> {
    let (r, _) = amplitudes(polarization, ambient, film, substrate, wavelength, angle)?;
    value(r.norm_sqr())
}

/// Tells you how much of the light goes through one film into the substrate. You need it to design
/// a filter or a window coating.
///
/// The dimensionless film transmittance `T = |t|^2 f_s / f_0`, using the flux
/// factors of [`crate::interface`]. Thickness and vacuum wavelength share a length
/// unit; indices are dimensionless and the incidence angle is in radians.
///
/// # Usage
///
/// Compute the dimensionless transmitted flux fraction `T` of one coherent film.
/// Use [`film_transmission`] for the complex amplitude, or a stack function for multiple layers.
/// `ambient` is a finite positive lossless index; film and substrate indices are
/// finite `n + i k` with `n > 0`, `k >= 0`, all dimensionless. Film thickness is finite
/// and nonnegative; vacuum `wavelength` is finite and positive in the same length unit.
/// `angle` is finite in `[0, pi/2)` radians from the normal; choose `S` or `P` polarization.
/// Do not mix thickness and wavelength units or confuse amplitude with flux.
/// Use the incoherent slab functions when interference is averaged out.
///
/// # Errors
///
/// [`Error::InvalidInput`] for the input rules of [`film_reflection`]: positive finite
/// ambient and wavelength, passive finite indices, nonnegative finite thickness,
/// and finite angle in `[0, pi/2)`. Checks follow argument order.
/// [`Error::NoValue`] for nonpositive incident energy flux or a nonfinite result.
///
/// # Examples
///
/// ```
/// use ricemath_thinfilm::film_transmittance;
/// use ricemath_thinfilm::{Complex, Layer, Polarization};
/// let t = film_transmittance(Polarization::S, 1.0_f64,
///     Layer::new(Complex::real(1.0), 0.0), Complex::real(1.5), 550.0, 0.0).unwrap();
/// assert!((t - 0.96).abs() < 1e-15);
/// ```
///
/// # See also
///
/// - [`film_transmission`]: complex transmitted amplitude.
/// - [`film_reflectance`]: reflected flux fraction.
/// - [`stack_transmittance`](crate::stack_transmittance): multiple coherent layers.
/// - [`slab_transmittance`](crate::slab_transmittance): incoherent bare slab.
///
/// # How it fits
///
/// This is [`film_transmission`] as a power share. For many layers, use
/// [`stack_transmittance`](crate::stack::stack_transmittance). Check the balance with
/// [`stack_absorptance`](crate::stack::stack_absorptance). The method is explained in
/// [Transmittance](https://en.wikipedia.org/wiki/Transmittance).
///
/// # References
///
/// - Method: `docs/methods/film.md#film_transmittance`.
/// - Born, M.; Wolf, E., Principles of Optics; locator: missing; read: none; role: formula.
/// - Gap: named source not read (read: none) and no full derivation.
pub fn film_transmittance<T: Float>(
    polarization: Polarization,
    ambient: T,
    film: Layer<T>,
    substrate: Complex<T>,
    wavelength: T,
    angle: T,
) -> Result<T, Error> {
    let (_, t) = amplitudes(polarization, ambient, film, substrate, wavelength, angle)?;
    power_transmittance(
        polarization,
        t,
        Complex::real(ambient),
        substrate,
        ambient * angle.sin(),
    )
}

fn check_angle<T: Float>(angle: T) -> Result<(), Error> {
    if !angle.is_finite() || angle < T::ZERO || angle >= T::PI * T::HALF {
        return Err(invalid("angle", "must be finite and in [0, pi/2)"));
    }
    Ok(())
}

/// The normal index `q = sqrt(n^2 - xi^2)` of a real film index, with `xi = ambient sin(angle)`.
fn real_q<T: Float>(ambient: T, film_index: T, angle: T) -> Result<T, Error> {
    let xi = ambient * angle.sin();
    let diff = film_index * film_index - xi * xi;
    if diff <= T::ZERO {
        return Err(no_value("film index is not above the ambient sine"));
    }
    value(diff.sqrt())
}

/// The complex phase thickness `beta = 2 pi d q1 / wavelength` of the film, as used in
/// [`film_reflection`] (same operation order).
///
/// # Usage
///
/// Compute `beta` to find the interference order of one film. The input rules are those of
/// [`film_reflectance`]: `ambient` finite and positive, film index valid, thickness finite
/// and nonnegative, `wavelength` finite and positive in the same unit, `angle` in `[0, pi/2)`.
///
/// # Errors
///
/// [`Error::InvalidInput`] names the first invalid argument. [`Error::NoValue`] means a
/// nonfinite result.
///
/// # Examples
///
/// ```
/// use ricemath_thinfilm::film::film_phase_thickness;
/// use ricemath_thinfilm::{Complex, Layer};
/// let b = film_phase_thickness(1.0_f64, Layer::new(Complex::real(2.0), 137.5), 550.0, 0.0).unwrap();
/// assert!((b.re - core::f64::consts::PI).abs() < 1e-12 && b.im.abs() < 1e-15);
/// ```
///
/// # See also
///
/// - [`film_reflection`]: the amplitude that uses `beta`.
/// - [`film_extremum_wavelength`]: wavelengths where `2 beta` is a multiple of pi.
///
/// # References
///
/// - Method: `docs/methods/film.md#film_phase_thickness`.
/// - Born, M.; Wolf, E., Principles of Optics; locator: missing; read: none; role: see-also.
pub fn film_phase_thickness<T: Float>(
    ambient: T,
    film: Layer<T>,
    wavelength: T,
    angle: T,
) -> Result<Complex<T>, Error> {
    check_positive("ambient", ambient)?;
    check_index("film", film.index)?;
    check_non_negative("film", film.thickness)?;
    check_positive("wavelength", wavelength)?;
    check_angle(angle)?;
    let xi = ambient * angle.sin();
    let beta = q_of(film.index, xi).scale((T::PI * T::TWO) * (film.thickness / wavelength));
    value_complex(beta)
}

/// The vacuum wavelength of the interference extremum of `order`: `lambda = 4 d q / order`,
/// with `q = sqrt(n^2 - xi^2)` and `xi = ambient sin(angle)` (that is, `2 beta = order pi`).
///
/// # Usage
///
/// Odd and even orders are the two kinds of extremum (maximum and minimum of `R` swap with
/// the index order of the stack). Real indices below the critical angle make `R` monotonic in
/// `cos 2 beta`, so the extrema lie at `2 beta = m pi`. The film has no dispersion here.
///
/// # Errors
///
/// [`Error::InvalidInput`]: `ambient`, `film_index` and `thickness` finite and positive;
/// `angle` finite in `[0, pi/2)`; `order` a whole number at least 1. [`Error::NoValue`]
/// when `film_index` is not above `ambient sin(angle)`.
///
/// # Examples
///
/// ```
/// use ricemath_thinfilm::film::film_extremum_wavelength;
/// let l = film_extremum_wavelength(1.0_f64, 2.0, 275.0, 0.0, 4.0).unwrap();
/// assert!((l - 550.0).abs() < 1e-12);
/// ```
///
/// # See also
///
/// - [`film_thickness_from_fringes`]: the inverse, from two extrema.
/// - [`film_phase_thickness`]: the phase `beta`.
///
/// # References
///
/// - Method: `docs/methods/film.md#film_extremum_wavelength`.
/// - Born, M.; Wolf, E., Principles of Optics; locator: missing; read: none; role: see-also.
pub fn film_extremum_wavelength<T: Float>(
    ambient: T,
    film_index: T,
    thickness: T,
    angle: T,
    order: T,
) -> Result<T, Error> {
    check_positive("ambient", ambient)?;
    check_positive("film_index", film_index)?;
    check_positive("thickness", thickness)?;
    check_angle(angle)?;
    check_positive("order", order)?;
    if order < T::ONE || libm::floor(order.to_f64()) < order.to_f64() {
        return Err(invalid("order", "must be a whole number >= 1"));
    }
    let q = real_q(ambient, film_index, angle)?;
    value(((T::TWO * T::TWO) * thickness * q) / order)
}

/// The film thickness from two adjacent extrema of one kind (orders `m` and `m + 2`):
/// `d = l1 l2 / (2 q |l1 - l2|)`, with `q = sqrt(n^2 - xi^2)`.
///
/// # Usage
///
/// Read the thickness of a transparent film from the vacuum wavelengths of two neighbouring
/// maxima (or two neighbouring minima) of the reflectance. Thickness and wavelengths share a
/// length unit. The film has no dispersion here.
///
/// # Errors
///
/// [`Error::InvalidInput`]: `ambient`, `film_index`, `angle`, `wavelength_1` and `wavelength_2`
/// invalid, or equal wavelengths (`wavelength_2`). [`Error::NoValue`] when `film_index` is
/// not above `ambient sin(angle)`.
///
/// # Examples
///
/// ```
/// use ricemath_thinfilm::film::film_thickness_from_fringes;
/// let d = film_thickness_from_fringes(1.0_f64, 2.0, 0.0, 400.0, 600.0).unwrap();
/// assert!((d - 300.0).abs() < 1e-12);
/// ```
///
/// # See also
///
/// - [`film_extremum_wavelength`]: the forward relation.
///
/// # References
///
/// - Method: `docs/methods/film.md#film_thickness_from_fringes`.
/// - Born, M.; Wolf, E., Principles of Optics; locator: missing; read: none; role: see-also.
pub fn film_thickness_from_fringes<T: Float>(
    ambient: T,
    film_index: T,
    angle: T,
    wavelength_1: T,
    wavelength_2: T,
) -> Result<T, Error> {
    check_positive("ambient", ambient)?;
    check_positive("film_index", film_index)?;
    check_angle(angle)?;
    check_positive("wavelength_1", wavelength_1)?;
    check_positive("wavelength_2", wavelength_2)?;
    let gap = (wavelength_1 - wavelength_2).abs();
    if gap <= T::ZERO {
        return Err(invalid("wavelength_2", "must differ from wavelength_1"));
    }
    let q = real_q(ambient, film_index, angle)?;
    value((wavelength_1 * wavelength_2) / ((T::TWO * q) * gap))
}
