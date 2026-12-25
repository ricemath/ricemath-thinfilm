//! One plane interface: the normal index of a medium, the Fresnel coefficients and the
//! reflectance and transmittance of the interface, for `s` and `p` polarization at any angle and
//! for absorbing media.
//!
//! Model (design point C2, `PLAN.md`): time factor `exp(-i omega t)`; a medium has the complex
//! refractive index `N = n + i k` with `n > 0`, `k >= 0`. The tangential index
//! `xi = n0 sin(theta0)` is the same in every medium of a stack (Snell's law); `n0` and
//! `theta0` are the index and the angle of incidence in the first medium. The normal index of a
//! medium is `q = N cos(theta) = sqrt(N^2 - xi^2)`, with the root of the forward wave:
//! `Im q > 0`, or `Re q >= 0` when `Im q = 0` (an evanescent wave decays away from the
//! interface).
//!
//! Fresnel coefficients (amplitude ratios of the electric field; the `p` convention of Born
//! and Wolf, so that `r_p = -r_s` at normal incidence):
//!
//! ```text
//! r_s = (q_i - q_t) / (q_i + q_t)                 t_s = 2 q_i / (q_i + q_t)
//! r_p = (N_t^2 q_i - N_i^2 q_t) / (N_t^2 q_i + N_i^2 q_t)
//! t_p = 2 N_i N_t q_i / (N_t^2 q_i + N_i^2 q_t)
//! ```
//!
//! The reflectance is `|r|^2`. The transmittance is the ratio of the normal energy fluxes:
//! `T = |t|^2 f_t / f_i` with `f = Re q` (`s`) or `f = Re(N conj(q) / conj(N))` (`p`).
//!
//! Method (keep the operation order: the tolerance factors of the fixture rows were measured
//! for it, `tools/oracle/mirror.py`): `q = sqrt((N - xi)(N + xi))` (the factored form, no
//! cancellation of `N^2 - xi^2`), then the branch rule; the coefficients as written above, with
//! `u = (N_t N_t) q_i`, `v = (N_i N_i) q_t`, `den = u + v`, `t_p = ((N_i N_t) q_i) 2 / den`;
//! the complex operations of [`Complex`] (Smith's division).

use crate::complex::Complex;
use crate::error::{
    Error, check_index, check_non_negative, check_positive, no_value, value, value_complex,
};
use crate::float::Float;
use crate::types::Polarization;

/// The normal index `q = sqrt((N - xi)(N + xi))` with the branch rule of the module doc
/// (crate-internal; no input check).
pub(crate) fn q_of<T: Float>(n: Complex<T>, xi: T) -> Complex<T> {
    let a = Complex::new(n.re - xi, n.im);
    let b = Complex::new(n.re + xi, n.im);
    let q = (a * b).sqrt();
    if q.im < T::ZERO || (q.im != T::ZERO && q.re < T::ZERO) {
        -q
    } else {
        q
    }
}

/// The Fresnel coefficients `(r, t)` from the incident medium `ni` into the medium `nt` at the
/// tangential index `xi` (crate-internal; no input check; a zero denominator gives values that
/// are not finite).
pub(crate) fn coefficients<T: Float>(
    polarization: Polarization,
    ni: Complex<T>,
    nt: Complex<T>,
    xi: T,
) -> (Complex<T>, Complex<T>) {
    let qi = q_of(ni, xi);
    let qt = q_of(nt, xi);
    match polarization {
        Polarization::S => {
            let den = qi + qt;
            ((qi - qt) / den, qi.scale(T::TWO) / den)
        }
        Polarization::P => {
            let u = (nt * nt) * qi;
            let v = (ni * ni) * qt;
            let den = u + v;
            ((u - v) / den, ((ni * nt) * qi).scale(T::TWO) / den)
        }
    }
}

/// The factor of the normal energy flux of a wave with the normal index `q` in the medium `n`:
/// `Re q` (`s`) or `Re((n conj(q)) / conj(n))` (`p`) (crate-internal).
pub(crate) fn flux<T: Float>(polarization: Polarization, n: Complex<T>, q: Complex<T>) -> T {
    match polarization {
        Polarization::S => q.re,
        Polarization::P => ((n * q.conj()) / n.conj()).re,
    }
}

/// The transmittance `|t|^2 (f_t / f_i)` of a total transmission coefficient `t` from the
/// medium `ni` into the medium `nt` (crate-internal). [`Error::NoValue`] when `f_i <= 0` (no
/// energy flux in the incident medium) or the result is not finite.
pub(crate) fn power_transmittance<T: Float>(
    polarization: Polarization,
    t: Complex<T>,
    ni: Complex<T>,
    nt: Complex<T>,
    xi: T,
) -> Result<T, Error> {
    let fi = flux(polarization, ni, q_of(ni, xi));
    if fi > T::ZERO {
        value(t.norm_sqr() * (flux(polarization, nt, q_of(nt, xi)) / fi))
    } else {
        Err(no_value("no energy flux in the incident medium"))
    }
}

fn check_interface<T: Float>(
    incident: Complex<T>,
    transmitted: Complex<T>,
    tangential_index: T,
) -> Result<(), Error> {
    check_index("incident", incident)?;
    check_index("transmitted", transmitted)?;
    check_non_negative("tangential_index", tangential_index)
}

/// Tells you how fast a light wave moves toward a boundary in a material, at a given angle. You
/// need it as a step to other boundary results.
///
/// The normal index `q = N cos(theta) = sqrt(N^2 - xi^2)` of a medium with the complex
/// refractive index `index` at the tangential index `xi = n0 sin(theta0)`.
///
/// The root is the forward wave: `Im q > 0`, or `Re q >= 0` when `Im q = 0`. Above the
/// critical angle of a lossless medium (`xi > n`) `q` is `i sqrt(xi^2 - n^2)`.
///
/// # Usage
///
/// Use this to obtain the forward-wave normal index for phase or decay calculations;
/// use [`crate::refraction_angle`] for a real refraction angle in lossless media.
/// `index = n + i k` is dimensionless, with finite `n > 0` and finite `k >= 0`.
/// `tangential_index = n0 sin(theta0)` is dimensionless, finite and at least 0;
/// `theta0` is in radians. Pass this index, rather than the angle itself.
/// At or above the critical value (`xi >= n`, lossless medium), the result is zero
/// or imaginary; this is allowed and does not describe a propagating wave.
///
/// # Errors
///
/// [`Error::InvalidInput`] for `index` unless its parts are finite with real part
/// `> 0` and imaginary part `>= 0`, or for `tangential_index` unless finite and `>= 0`.
/// [`Error::NoValue`] if the computed normal index is not finite.
///
/// # Precision and provenance
///
/// For `f32` the whole computation runs in `f32`; there is no widening to `f64`, and the
/// tolerance of an `f32` result is wider than that of `f64`. The formula is from the
/// spec of this crate; no external source text was read (read status: none). The
/// citation locator is missing, so no page or equation number is given.
///
/// # Examples
///
/// ```
/// use ricemath_thinfilm::{Complex, normal_index};
/// // Glass at 30 degrees in air: xi = 0.5, q = sqrt(2).
/// let q = normal_index(Complex::new(1.5_f64, 0.0), 0.5).unwrap();
/// assert!((q.re - 2.0_f64.sqrt()).abs() <= 16.0 * f64::EPSILON);
/// assert_eq!(q.im.to_bits(), 0.0_f64.to_bits());
/// ```
///
/// # See also
///
/// [`crate::refraction_angle`] gives a lossless refraction angle;
/// [`fresnel_reflection`] gives the interface amplitude reflection coefficient.
///
/// # How it fits
///
/// It is the first step inside [`fresnel_reflection`] and [`fresnel_transmission`]. The film and
/// stack functions call it for each layer. The method is explained in [Refractive
/// index](https://en.wikipedia.org/wiki/Refractive_index).
///
/// # References
///
/// - Method: `docs/methods/interface.md#normal_index`.
/// - Born, M.; Wolf, E., Principles of Optics; locator: missing; read: none; role: see-also.
pub fn normal_index<T: Float>(index: Complex<T>, tangential_index: T) -> Result<Complex<T>, Error> {
    check_index("index", index)?;
    check_non_negative("tangential_index", tangential_index)?;
    value_complex(q_of(index, tangential_index))
}

/// Tells you the size and phase of the reflected wave at one boundary. You need it when you build a
/// stack by hand.
///
/// The Fresnel amplitude reflection coefficient `r` from the medium `incident` into the medium
/// `transmitted` at the tangential index `xi` (module doc: formula and `p` convention).
///
/// # Usage
///
/// Use this for the reflected electric-field amplitude, including phase;
/// use [`interface_reflectance`] for the reflected power fraction.
/// Choose `polarization` as `S` or `P`. Both complex indices are dimensionless,
/// with finite real part `> 0` and finite imaginary part `>= 0`.
/// `tangential_index = n0 sin(theta0)` must be dimensionless, finite and `>= 0`;
/// pass the tangential index, rather than an angle in radians.
/// The `p` convention gives `r_p = -r_s` at normal incidence.
///
/// # Errors
///
/// [`Error::InvalidInput`] for `incident` or `transmitted` unless both parts are finite
/// with real part `> 0` and imaginary part `>= 0`, or for `tangential_index` unless
/// finite and `>= 0`. [`Error::NoValue`] for a zero Fresnel denominator or a nonfinite result.
///
/// # Examples
///
/// ```
/// use ricemath_thinfilm::{Complex, Polarization, fresnel_reflection};
/// let air = Complex::new(1.0_f64, 0.0);
/// let glass = Complex::new(1.5, 0.0);
/// let r = fresnel_reflection(Polarization::S, air, glass, 0.0).unwrap();
/// assert!((r.re + 0.2).abs() <= 16.0 * f64::EPSILON);
/// assert_eq!(r.im.to_bits(), 0.0_f64.to_bits());
/// ```
///
/// # See also
///
/// [`interface_reflectance`] gives reflected power; [`fresnel_transmission`] gives
/// transmitted amplitude; [`crate::film_reflection`] includes one film.
///
/// # How it fits
///
/// The power share is [`interface_reflectance`]. The transmitted wave is [`fresnel_transmission`].
/// The film and stack functions use these coefficients for every boundary inside them. The method
/// is explained in [Fresnel equations](https://en.wikipedia.org/wiki/Fresnel_equations).
///
/// # References
///
/// - Method: `docs/methods/interface.md#fresnel_reflection`.
/// - Born, M.; Wolf, E., Principles of Optics; locator: missing; read: none; role: formula.
/// - Gap: named source not read (read: none) and no full derivation.
pub fn fresnel_reflection<T: Float>(
    polarization: Polarization,
    incident: Complex<T>,
    transmitted: Complex<T>,
    tangential_index: T,
) -> Result<Complex<T>, Error> {
    check_interface(incident, transmitted, tangential_index)?;
    value_complex(coefficients(polarization, incident, transmitted, tangential_index).0)
}

/// Tells you the size and phase of the wave that crosses one boundary. You need it when you build a
/// stack by hand.
///
/// The Fresnel amplitude transmission coefficient `t` from the medium `incident` into the
/// medium `transmitted` at the tangential index `xi` (module doc: formula and `p` convention).
///
/// # Usage
///
/// Use this for the transmitted electric-field amplitude, including phase;
/// use [`interface_transmittance`] for the transmitted power fraction.
/// Choose `polarization` as `S` or `P`. Both complex indices are dimensionless,
/// with finite real part `> 0` and finite imaginary part `>= 0`.
/// `tangential_index = n0 sin(theta0)` must be dimensionless, finite and `>= 0`;
/// pass the tangential index, rather than an angle in radians.
/// Do not square `t` alone to obtain power: the normal flux ratio is also needed.
///
/// # Errors
///
/// [`Error::InvalidInput`] for `incident` or `transmitted` unless both parts are finite
/// with real part `> 0` and imaginary part `>= 0`, or for `tangential_index` unless
/// finite and `>= 0`. [`Error::NoValue`] for a zero Fresnel denominator or a nonfinite result.
///
/// # Examples
///
/// ```
/// use ricemath_thinfilm::{Complex, Polarization, fresnel_transmission};
/// let air = Complex::new(1.0_f64, 0.0);
/// let glass = Complex::new(1.5, 0.0);
/// let t = fresnel_transmission(Polarization::P, air, glass, 0.0).unwrap();
/// assert!((t.re - 0.8).abs() <= 16.0 * f64::EPSILON);
/// ```
///
/// # See also
///
/// [`interface_transmittance`] includes the flux ratio; [`fresnel_reflection`] gives
/// reflected amplitude; [`crate::film_transmission`] includes one film.
///
/// # How it fits
///
/// The power share is [`interface_transmittance`]. The reflected wave is [`fresnel_reflection`].
/// The method is explained in [Fresnel equations](https://en.wikipedia.org/wiki/Fresnel_equations).
///
/// # References
///
/// - Method: `docs/methods/interface.md#fresnel_transmission`.
/// - Born, M.; Wolf, E., Principles of Optics; locator: missing; read: none; role: formula.
/// - Gap: named source not read (read: none) and no full derivation.
pub fn fresnel_transmission<T: Float>(
    polarization: Polarization,
    incident: Complex<T>,
    transmitted: Complex<T>,
    tangential_index: T,
) -> Result<Complex<T>, Error> {
    check_interface(incident, transmitted, tangential_index)?;
    value_complex(coefficients(polarization, incident, transmitted, tangential_index).1)
}

/// Tells you how much of the light one boundary reflects. You need it to find the loss at a glass
/// surface.
///
/// The reflectance `R = |r|^2` of one interface.
///
/// # Usage
///
/// Use this for the dimensionless reflected power fraction at a bare interface;
/// use [`crate::film_reflectance`] when a coating is present.
/// Choose `polarization` as `S` or `P`. Both complex indices are dimensionless,
/// with finite real part `> 0` and finite imaginary part `>= 0`.
/// `tangential_index = n0 sin(theta0)` must be dimensionless, finite and `>= 0`;
/// pass the tangential index, rather than an angle in radians.
/// Reflectance discards phase; use [`fresnel_reflection`] if phase matters.
///
/// # Errors
///
/// [`Error::InvalidInput`] for `incident` or `transmitted` unless both parts are finite
/// with real part `> 0` and imaginary part `>= 0`, or for `tangential_index` unless
/// finite and `>= 0`. [`Error::NoValue`] for a zero Fresnel denominator or a nonfinite result.
///
/// # Examples
///
/// ```
/// use ricemath_thinfilm::{Complex, Polarization, interface_reflectance};
/// let air = Complex::new(1.0_f64, 0.0);
/// let glass = Complex::new(1.5, 0.0);
/// let r = interface_reflectance(Polarization::S, air, glass, 0.0).unwrap();
/// assert!((r - 0.04).abs() <= 16.0 * f64::EPSILON);
/// ```
///
/// # See also
///
/// [`fresnel_reflection`] retains phase; [`interface_transmittance`] gives transmitted
/// power; [`crate::stack_reflectance`] includes multiple coherent layers.
///
/// # How it fits
///
/// Use it for one boundary. A coating needs [`film_reflectance`](crate::film::film_reflectance) or
/// [`stack_reflectance`](crate::stack::stack_reflectance). The same boundary gives
/// [`interface_transmittance`] for the part that goes through. The method is explained in
/// [Reflectance](https://en.wikipedia.org/wiki/Reflectance).
///
/// # References
///
/// - Method: `docs/methods/interface.md#interface_reflectance`.
/// - Born, M.; Wolf, E., Principles of Optics; locator: missing; read: none; role: formula.
/// - Gap: named source not read (read: none) and no full derivation.
pub fn interface_reflectance<T: Float>(
    polarization: Polarization,
    incident: Complex<T>,
    transmitted: Complex<T>,
    tangential_index: T,
) -> Result<T, Error> {
    check_interface(incident, transmitted, tangential_index)?;
    value(
        coefficients(polarization, incident, transmitted, tangential_index)
            .0
            .norm_sqr(),
    )
}

/// Tells you how much of the light goes through one boundary. You need it to find how much light a
/// surface lets in.
///
/// The transmittance `T = |t|^2 f_t / f_i` of one interface: the ratio of the normal energy
/// fluxes (module doc). For two lossless media `R + T = 1`.
///
/// # Usage
///
/// Use this for dimensionless transmitted power, including the normal flux ratio;
/// use [`fresnel_transmission`] for electric-field amplitude and phase.
/// Choose `polarization` as `S` or `P`. Both complex indices are dimensionless,
/// with finite real part `> 0` and finite imaginary part `>= 0`.
/// `tangential_index = n0 sin(theta0)` must be dimensionless, finite and `>= 0`;
/// pass the tangential index, rather than an angle in radians.
/// An evanescent incident wave has no normal energy flux and gives no transmittance.
///
/// # Errors
///
/// [`Error::InvalidInput`] for `incident` or `transmitted` unless both parts are finite
/// with real part `> 0` and imaginary part `>= 0`, or for `tangential_index` unless
/// finite and `>= 0`. [`Error::NoValue`] for a zero Fresnel denominator or a nonfinite result.
/// [`Error::NoValue`] also occurs when the incident normal energy flux is `<= 0`
/// (for example, an evanescent incident wave).
///
/// # Examples
///
/// ```
/// use ricemath_thinfilm::{Complex, Polarization, interface_transmittance};
/// let air = Complex::new(1.0_f64, 0.0);
/// let glass = Complex::new(1.5, 0.0);
/// let t = interface_transmittance(Polarization::S, air, glass, 0.0).unwrap();
/// assert!((t - 0.96).abs() <= 16.0 * f64::EPSILON);
/// ```
///
/// # See also
///
/// [`fresnel_transmission`] gives amplitude; [`interface_reflectance`] gives reflected
/// power; [`crate::stack_transmittance`] includes multiple coherent layers.
///
/// # How it fits
///
/// Use it with [`interface_reflectance`] for one boundary. For a stack, use
/// [`stack_transmittance`](crate::stack::stack_transmittance). The method is explained in
/// [Transmittance](https://en.wikipedia.org/wiki/Transmittance).
///
/// # References
///
/// - Method: `docs/methods/interface.md#interface_transmittance`.
/// - Born, M.; Wolf, E., Principles of Optics; locator: missing; read: none; role: formula.
/// - Gap: named source not read (read: none) and no full derivation.
pub fn interface_transmittance<T: Float>(
    polarization: Polarization,
    incident: Complex<T>,
    transmitted: Complex<T>,
    tangential_index: T,
) -> Result<T, Error> {
    check_interface(incident, transmitted, tangential_index)?;
    let (_, t) = coefficients(polarization, incident, transmitted, tangential_index);
    power_transmittance(polarization, t, incident, transmitted, tangential_index)
}

fn rough_amplitude<T: Float>(
    p: Polarization,
    media: (Complex<T>, Complex<T>, T),
    wavelength: T,
    roughness: T,
    kind: u8,
) -> Result<Complex<T>, Error> {
    let (ni, nt, xi) = media;
    check_interface(ni, nt, xi)?;
    check_positive("wavelength", wavelength)?;
    check_non_negative("roughness", roughness)?;
    let (r, t) = coefficients(p, ni, nt, xi);
    let base = if kind == 2 { t } else { r };
    if roughness == T::ZERO {
        return value_complex(base);
    }
    let factor = (T::TWO * T::PI) / wavelength;
    let k1 = q_of(ni, xi).scale(factor);
    let k2 = q_of(nt, xi).scale(factor);
    let exponent = match kind {
        0 => (k1 * k2).scale(-T::TWO * (roughness * roughness)),
        1 => (k1 * k1).scale(-T::TWO * (roughness * roughness)),
        _ => ((k1 - k2) * (k1 - k2)).scale((roughness * roughness) * T::HALF),
    };
    value_complex(base * Complex::new(exponent.im, -exponent.re).cis())
}

/// Rough-interface amplitude: `r exp(-2 k1 k2 sigma^2)`.
/// # Usage
/// Dimensionless indices and xi; wavelength and roughness share units; `kj = 2 pi qj / wavelength`.
/// # Errors
/// [`Error::InvalidInput`] for invalid indices, xi < 0, wavelength <= 0, sigma < 0
/// or nonfinite inputs (argument order); [`Error::NoValue`] for nonfinite results.
/// # Examples
/// ```
/// use ricemath_thinfilm::{Complex, Polarization, interface::rough_reflection};
/// let z = rough_reflection(Polarization::S, Complex::real(1.0_f64), Complex::real(1.5), 0.0, 550.0, 2.0).unwrap();
/// ```
/// # See also
/// [`fresnel_reflection`], [`fresnel_transmission`].
///
/// # References
///
/// - Method: `docs/methods/interface.md#rough_reflection`.
/// - Born, M.; Wolf, E., Principles of Optics; locator: missing; read: none; role: formula.
/// - Névot, L.; Croce, P., Caractérisation des surfaces par réflexion rasante de rayons X. Application à l'étude du polissage de quelques verres silicates; locator: missing; read: none; role: see-also.
/// - Gap: named source not read (read: none) and no full derivation.
pub fn rough_reflection<T: Float>(
    polarization: Polarization,
    incident: Complex<T>,
    transmitted: Complex<T>,
    tangential_index: T,
    wavelength: T,
    roughness: T,
) -> Result<Complex<T>, Error> {
    let media = (incident, transmitted, tangential_index);
    rough_amplitude(polarization, media, wavelength, roughness, 0)
}

/// Rough-interface amplitude: `r exp(-2 k1^2 sigma^2)`.
/// # Usage
/// Dimensionless indices and xi; wavelength and roughness share units; `kj = 2 pi qj / wavelength`.
/// # Errors
/// [`Error::InvalidInput`] for invalid indices, xi < 0, wavelength <= 0, sigma < 0
/// or nonfinite inputs (argument order); [`Error::NoValue`] for nonfinite results.
/// # Examples
/// ```
/// use ricemath_thinfilm::{Complex, Polarization, interface::debye_waller_reflection};
/// let z = debye_waller_reflection(Polarization::S, Complex::real(1.0_f64), Complex::real(1.5), 0.0, 550.0, 2.0).unwrap();
/// ```
/// # See also
/// [`fresnel_reflection`], [`fresnel_transmission`].
///
/// # References
///
/// - Method: `docs/methods/interface.md#debye_waller_reflection`.
/// - Born, M.; Wolf, E., Principles of Optics; locator: missing; read: none; role: formula.
/// - Gap: named source not read (read: none) and no full derivation.
pub fn debye_waller_reflection<T: Float>(
    polarization: Polarization,
    incident: Complex<T>,
    transmitted: Complex<T>,
    tangential_index: T,
    wavelength: T,
    roughness: T,
) -> Result<Complex<T>, Error> {
    let media = (incident, transmitted, tangential_index);
    rough_amplitude(polarization, media, wavelength, roughness, 1)
}

/// Rough-interface amplitude: `t exp((k1-k2)^2 sigma^2 / 2)`.
/// # Usage
/// Dimensionless indices and xi; wavelength and roughness share units; `kj = 2 pi qj / wavelength`.
/// # Errors
/// [`Error::InvalidInput`] for invalid indices, xi < 0, wavelength <= 0, sigma < 0
/// or nonfinite inputs (argument order); [`Error::NoValue`] for nonfinite results.
/// # Examples
/// ```
/// use ricemath_thinfilm::{Complex, Polarization, interface::rough_transmission};
/// let z = rough_transmission(Polarization::S, Complex::real(1.0_f64), Complex::real(1.5), 0.0, 550.0, 2.0).unwrap();
/// ```
/// # See also
/// [`fresnel_reflection`], [`fresnel_transmission`].
///
/// # References
///
/// - Method: `docs/methods/interface.md#rough_transmission`.
/// - Born, M.; Wolf, E., Principles of Optics; locator: missing; read: none; role: formula.
/// - Gap: named source not read (read: none) and no full derivation.
pub fn rough_transmission<T: Float>(
    polarization: Polarization,
    incident: Complex<T>,
    transmitted: Complex<T>,
    tangential_index: T,
    wavelength: T,
    roughness: T,
) -> Result<Complex<T>, Error> {
    let media = (incident, transmitted, tangential_index);
    rough_amplitude(polarization, media, wavelength, roughness, 2)
}

/// Rough-interface power: `|rough_reflection|^2`.
/// # Usage
/// Dimensionless indices and xi; wavelength and roughness share units; `kj = 2 pi qj / wavelength`.
/// # Errors
/// [`Error::InvalidInput`] for invalid indices, xi < 0, wavelength <= 0, sigma < 0
/// or nonfinite inputs (argument order); [`Error::NoValue`] for nonfinite results.
/// # Examples
/// ```
/// use ricemath_thinfilm::{Complex, Polarization, interface::rough_interface_reflectance};
/// let z = rough_interface_reflectance(Polarization::S, Complex::real(1.0_f64), Complex::real(1.5), 0.0, 550.0, 2.0).unwrap();
/// ```
/// # See also
/// [`fresnel_reflection`], [`fresnel_transmission`].
///
/// # References
///
/// - Method: `docs/methods/interface.md#rough_interface_reflectance`.
/// - Born, M.; Wolf, E., Principles of Optics; locator: missing; read: none; role: formula.
/// - Névot, L.; Croce, P., Caractérisation des surfaces par réflexion rasante de rayons X. Application à l'étude du polissage de quelques verres silicates; locator: missing; read: none; role: see-also.
/// - Gap: named source not read (read: none) and no full derivation.
pub fn rough_interface_reflectance<T: Float>(
    polarization: Polarization,
    incident: Complex<T>,
    transmitted: Complex<T>,
    tangential_index: T,
    wavelength: T,
    roughness: T,
) -> Result<T, Error> {
    let media = (incident, transmitted, tangential_index);
    value(rough_amplitude(polarization, media, wavelength, roughness, 0)?.norm_sqr())
}

// Uncertainty entry points share the plain module namespace.
pub use crate::uncertain::{
    debye_waller_reflection_propagate, debye_waller_reflection_u, fresnel_reflection_propagate,
    fresnel_reflection_u, fresnel_transmission_propagate, fresnel_transmission_u,
    interface_reflectance_propagate, interface_reflectance_u, interface_transmittance_propagate,
    interface_transmittance_u, normal_index_propagate, normal_index_u, rough_reflection_propagate,
    rough_reflection_u,
};

#[cfg(test)]
mod tests {
    use super::{coefficients, flux, q_of};
    use crate::complex::Complex;
    use crate::float::Float;
    use crate::types::Polarization;

    #[test]
    fn branch_rule() {
        // Above the critical angle of a lossless medium the root is +i sqrt(xi^2 - n^2).
        let q = q_of(Complex::new(1.0_f64, 0.0), 1.5);
        assert!(Float::abs(q.re) <= 0.0 && Float::abs(q.im - Float::sqrt(1.25_f64)) <= 4e-16);
        // An absorbing medium has Im q > 0.
        let q = q_of(Complex::new(0.05_f32, 3.1), 0.7);
        assert!(q.im > 0.0 && q.re > 0.0);
    }

    #[test]
    fn branch_rule_sign_and_zero_bits() {
        // A negative imaginary part (outside the public domain) is flipped to Im q > 0.
        let q = q_of(Complex::new(1.0_f64, -0.5), 0.3);
        let p = q_of(Complex::new(1.0_f64, 0.5), 0.3);
        assert!(q.im > 0.0 && p.im > 0.0);
        assert_eq!(q.im.to_bits(), p.im.to_bits());
        // xi equal to n: q is +0 + 0i, with no sign flip of the zero parts.
        let z = q_of(Complex::new(1.0_f64, 0.0), 1.0);
        assert_eq!(z.re.to_bits(), 0.0_f64.to_bits());
        assert_eq!(z.im.to_bits(), 0.0_f64.to_bits());
    }

    #[test]
    fn normal_incidence_convention() {
        let (n1, n2) = (Complex::new(1.0_f64, 0.0), Complex::new(1.5_f64, 0.0));
        let (rs, ts) = coefficients(Polarization::S, n1, n2, 0.0);
        let (rp, tp) = coefficients(Polarization::P, n1, n2, 0.0);
        assert!(Float::abs(rs.re + rp.re) <= 1e-16);
        assert!(Float::abs(ts.re - tp.re) <= 1e-16);
        assert!(Float::abs(flux(Polarization::P, n2, q_of(n2, 0.0)) - 1.5) <= 4e-16);
    }
}
