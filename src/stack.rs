//! A coherent multilayer stack: the amplitude coefficients, the reflectance, the transmittance
//! and the absorptance of any number of layers between a lossless ambient medium and a
//! substrate, for `s` and `p` polarization at any angle.
//!
//! `layers[0]` is next to the ambient medium and the last layer is next to the substrate. An
//! empty slice is the bare interface. The thickness and the wavelength are in one length unit
//! of the caller; angles are in radians from the normal; indices have no unit. The absorptance
//! is the fraction absorbed in the layers, `A = (1 - R) - T` (light that enters an absorbing
//! substrate counts in `T`).
//!
//! Inputs, checked first in the order of the arguments: `ambient` finite and greater than 0;
//! each layer index valid and each thickness finite and at least 0, else [`Error::InvalidInput`]
//! `"layers"`; `substrate` valid; `wavelength` finite and greater than 0; `angle` finite and
//! `0 <= angle < pi/2`, else [`Error::InvalidInput`] `"angle"`. A result that is not finite is
//! [`Error::NoValue`].
//!
//! Method: the Airy recursion from the substrate up. The operation order below is the one the
//! fixture bounds were measured for (`tools/oracle/mirror.py`). `coefficients`, `q_of` and
//! `power_transmittance` are the crate-internal helpers of [`crate::interface`]. The recursion
//! walks the slice from the last layer to the first and does not index it.
//!
//! ```text
//! xi = ambient * angle.sin();  n0 = Complex::real(ambient)
//! last = index of the last layer, or n0 for an empty slice
//! (g, tau) = coefficients(polarization, last, substrate, xi)
//! for each layer j from the last to the first, with before the medium before it:
//!     beta = q_of(layer.index, xi).scale((T::PI * T::TWO) * (layer.thickness / wavelength))
//!     e1 = beta.cis();  e2 = e1 * e1
//!     (rj, tj) = coefficients(polarization, before, layer.index, xi)
//!     x = g * e2;  den = Complex::real(T::ONE) + rj * x
//!     g = (rj + x) / den;  tau = ((tj * tau) * e1) / den
//! r = g;  t = tau;  R = g.norm_sqr()
//! T = power_transmittance(polarization, tau, n0, substrate, xi)
//! A = (T::ONE - R) - T
//! ```

use crate::complex::Complex;
use crate::error::{
    Error, check_finite, check_index, check_non_negative, check_positive, invalid, no_value, value,
    value_complex,
};
use crate::float::Float;
use crate::interface::{coefficients, flux, power_transmittance, q_of};
use crate::types::{Layer, Polarization};

/// `angle` is finite and `0 <= angle < pi/2`.
fn check_angle<T: Float>(angle: T) -> Result<(), Error> {
    check_finite("angle", angle)?;
    if angle >= T::ZERO && angle < T::PI * T::HALF {
        Ok(())
    } else {
        Err(invalid("angle", "must be at least 0 and less than pi/2"))
    }
}

/// Amplitude coefficients of one stack, plus the tangential index `xi`.
struct Amplitudes<T: Float> {
    reflection: Complex<T>,
    transmission: Complex<T>,
    tangential: T,
}

/// The Airy recursion without a visitor of its steps.
fn amplitudes<T: Float>(
    polarization: Polarization,
    ambient: T,
    layers: &[Layer<T>],
    substrate: Complex<T>,
    wavelength: T,
    angle: T,
) -> Result<Amplitudes<T>, Error> {
    recursion(
        polarization,
        ambient,
        layers,
        substrate,
        wavelength,
        angle,
        |_, _| (),
    )
}

/// The Airy recursion. Checks every input before any optical calculation, then gives `visit`
/// each layer number and `[g below, e1, x, t_j, den]` of the module doc, last layer first.
fn recursion<T: Float>(
    polarization: Polarization,
    ambient: T,
    layers: &[Layer<T>],
    substrate: Complex<T>,
    wavelength: T,
    angle: T,
    mut visit: impl FnMut(usize, [Complex<T>; 5]),
) -> Result<Amplitudes<T>, Error> {
    check_positive("ambient", ambient)?;
    for layer in layers {
        check_index("layers", layer.index)?;
        check_non_negative("layers", layer.thickness)?;
    }
    check_index("substrate", substrate)?;
    check_positive("wavelength", wavelength)?;
    check_angle(angle)?;

    let tangential = ambient * angle.sin();
    let incident = Complex::real(ambient);
    let last = layers.last().map_or(incident, |layer| layer.index);
    let (mut reflection, mut transmission) =
        coefficients(polarization, last, substrate, tangential);
    // Operation order of the module doc. The fixture bounds were measured for this order.
    for (j, layer) in layers.iter().enumerate().rev() {
        let before = j
            .checked_sub(1)
            .and_then(|i| layers.get(i))
            .map_or(incident, |previous| previous.index);
        let beta =
            q_of(layer.index, tangential).scale((T::PI * T::TWO) * (layer.thickness / wavelength));
        let phase = beta.cis();
        let round_trip = phase * phase;
        let (incoming, crossing) = coefficients(polarization, before, layer.index, tangential);
        let carried = reflection * round_trip;
        let denominator = Complex::real(T::ONE) + incoming * carried;
        visit(j, [reflection, phase, carried, crossing, denominator]);
        reflection = (incoming + carried) / denominator;
        transmission = ((crossing * transmission) * phase) / denominator;
    }
    Ok(Amplitudes {
        reflection,
        transmission,
        tangential,
    })
}

/// Tells you the size and phase of the reflected light wave from a stack of layers. You need it to
/// combine the phase with other results.
///
/// The amplitude reflection coefficient `r` of a coherent stack.
///
/// # Usage
///
/// Use this for reflected amplitude and phase; use [`stack_reflectance`] for power.
/// `ambient` is a finite real index `> 0`. Layer and `substrate` indices are
/// dimensionless, with finite real part `> 0` and finite imaginary part `>= 0`.
/// Layer thicknesses are finite and `>= 0`; `wavelength` is finite and `> 0`, in
/// the same length unit. `angle` is finite, in radians from the normal, `0 <= angle < pi/2`.
/// Choose `S` or `P`; order `layers` from ambient to substrate. An empty slice gives
/// the bare interface. Do not mix length units or supply the angle in degrees.
///
/// # Errors
///
/// [`Error::InvalidInput`] for nonfinite or nonpositive `ambient` or `wavelength`;
/// for `layers` if an index violates the real/imaginary ranges above or a thickness
/// is nonfinite or negative; for `substrate` if its index violates those ranges;
/// or for nonfinite `angle` or `angle` outside `0 <= angle < pi/2`.
/// [`Error::NoValue`] if `r` is nonfinite, for example after a zero recursion denominator.
///
/// # Examples
///
/// ```
/// use ricemath_thinfilm::{Complex, Layer, Polarization, stack_reflection};
/// // A lossless glass layer on glass, all lengths in nm, at normal incidence.
/// let layers = [Layer::new(Complex::new(1.5_f64, 0.0), 100.0)];
/// let result = stack_reflection(
///     Polarization::S, 1.0, &layers, Complex::new(1.5, 0.0), 600.0, 0.0,
/// ).unwrap();
/// assert!((result.re + 0.2).abs() <= 16.0 * f64::EPSILON);
/// assert!(result.im.abs() <= 16.0 * f64::EPSILON);
/// ```
///
/// # See also
///
/// [`stack_reflectance`] gives reflected power; [`stack_transmission`] gives transmitted
/// amplitude; [`crate::film_reflection`] handles a single film.
///
/// # How it fits
///
/// The square of its size is [`stack_reflectance`]. For one layer,
/// [`film_reflection`](crate::film::film_reflection) gives the same result. Call
/// [`stack_transmission`] for the wave that goes through. The method is explained in
/// [Transfer-matrix method
/// (optics)](https://en.wikipedia.org/wiki/Transfer-matrix_method_%28optics%29).
///
/// # References
///
/// - Method: `docs/methods/stack.md#stack_reflection`.
/// - Born, M.; Wolf, E., Principles of Optics; locator: missing; read: none; role: formula.
/// - Gap: named source not read (read: none) and no full derivation.
pub fn stack_reflection<T: Float>(
    polarization: Polarization,
    ambient: T,
    layers: &[Layer<T>],
    substrate: Complex<T>,
    wavelength: T,
    angle: T,
) -> Result<Complex<T>, Error> {
    amplitudes(polarization, ambient, layers, substrate, wavelength, angle)
        .and_then(|wave| value_complex(wave.reflection))
}

/// Tells you the size and phase of the light wave that goes through a stack of layers. You need it
/// to combine the phase with other results.
///
/// The amplitude transmission coefficient `t` of a coherent stack.
///
/// # Usage
///
/// Use this for transmitted amplitude and phase; use [`stack_transmittance`] for power.
/// `ambient` is a finite real index `> 0`. Layer and `substrate` indices are
/// dimensionless, with finite real part `> 0` and finite imaginary part `>= 0`.
/// Layer thicknesses are finite and `>= 0`; `wavelength` is finite and `> 0`, in
/// the same length unit. `angle` is finite, in radians from the normal, `0 <= angle < pi/2`.
/// Choose `S` or `P`; order `layers` from ambient to substrate. An empty slice gives
/// the bare interface. Do not mix length units or supply the angle in degrees.
///
/// # Errors
///
/// [`Error::InvalidInput`] for nonfinite or nonpositive `ambient` or `wavelength`;
/// for `layers` if an index violates the real/imaginary ranges above or a thickness
/// is nonfinite or negative; for `substrate` if its index violates those ranges;
/// or for nonfinite `angle` or `angle` outside `0 <= angle < pi/2`.
/// [`Error::NoValue`] if `t` is nonfinite, for example after a zero recursion denominator.
///
/// # Examples
///
/// ```
/// use ricemath_thinfilm::{Complex, Layer, Polarization, stack_transmission};
/// // A lossless glass layer on glass, all lengths in nm, at normal incidence.
/// let layers = [Layer::new(Complex::new(1.5_f64, 0.0), 100.0)];
/// let result = stack_transmission(
///     Polarization::S, 1.0, &layers, Complex::new(1.5, 0.0), 600.0, 0.0,
/// ).unwrap();
/// assert!(result.re.abs() <= 16.0 * f64::EPSILON);
/// assert!((result.im - 0.8).abs() <= 16.0 * f64::EPSILON);
/// ```
///
/// # See also
///
/// [`stack_transmittance`] includes the normal flux ratio; [`stack_reflection`] gives
/// reflected amplitude; [`crate::film_transmission`] handles a single film.
///
/// # How it fits
///
/// The power share is [`stack_transmittance`]. The reflected wave is [`stack_reflection`]. For one
/// layer, [`film_transmission`](crate::film::film_transmission) gives the same result. The method
/// is explained in [Transfer-matrix method
/// (optics)](https://en.wikipedia.org/wiki/Transfer-matrix_method_%28optics%29).
///
/// # References
///
/// - Method: `docs/methods/stack.md#stack_transmission`.
/// - Born, M.; Wolf, E., Principles of Optics; locator: missing; read: none; role: formula.
/// - Gap: named source not read (read: none) and no full derivation.
pub fn stack_transmission<T: Float>(
    polarization: Polarization,
    ambient: T,
    layers: &[Layer<T>],
    substrate: Complex<T>,
    wavelength: T,
    angle: T,
) -> Result<Complex<T>, Error> {
    amplitudes(polarization, ambient, layers, substrate, wavelength, angle)
        .and_then(|wave| value_complex(wave.transmission))
}

/// Tells you how much of the light a stack of layers reflects. You need it to design mirrors,
/// filters and anti-reflection coatings.
///
/// The reflectance `R = |r|^2` of a coherent stack.
///
/// # Usage
///
/// Use this for reflected power fraction; use [`stack_reflection`] to retain phase.
/// `ambient` is a finite real index `> 0`. Layer and `substrate` indices are
/// dimensionless, with finite real part `> 0` and finite imaginary part `>= 0`.
/// Layer thicknesses are finite and `>= 0`; `wavelength` is finite and `> 0`, in
/// the same length unit. `angle` is finite, in radians from the normal, `0 <= angle < pi/2`.
/// Choose `S` or `P`; order `layers` from ambient to substrate. An empty slice gives
/// the bare interface. Do not mix length units or supply the angle in degrees.
///
/// # Errors
///
/// [`Error::InvalidInput`] for nonfinite or nonpositive `ambient` or `wavelength`;
/// for `layers` if an index violates the real/imaginary ranges above or a thickness
/// is nonfinite or negative; for `substrate` if its index violates those ranges;
/// or for nonfinite `angle` or `angle` outside `0 <= angle < pi/2`.
/// [`Error::NoValue`] if `R` is nonfinite, for example after a zero recursion denominator.
///
/// # Examples
///
/// ```
/// use ricemath_thinfilm::{Complex, Layer, Polarization, stack_reflectance};
/// // A lossless glass layer on glass, all lengths in nm, at normal incidence.
/// let layers = [Layer::new(Complex::new(1.5_f64, 0.0), 100.0)];
/// let result = stack_reflectance(
///     Polarization::S, 1.0, &layers, Complex::new(1.5, 0.0), 600.0, 0.0,
/// ).unwrap();
/// assert!((result - 0.04).abs() <= 16.0 * f64::EPSILON);
/// ```
///
/// # See also
///
/// [`stack_reflection`] retains phase; [`stack_transmittance`] gives transmitted power;
/// [`crate::film_reflectance`] handles a single film; [`crate::bragg_reflectance`]
/// handles a quarter-wave mirror at its design wavelength.
///
/// # How it fits
///
/// For one layer, [`film_reflectance`](crate::film::film_reflectance) gives the same value. The
/// rest of the light is split between [`stack_transmittance`] and [`stack_absorptance`]. For thick
/// layers without fringes, use [`slab_reflectance`](crate::incoherent::slab_reflectance). The
/// method is explained in [Optical coating](https://en.wikipedia.org/wiki/Optical_coating).
///
/// # References
///
/// - Method: `docs/methods/stack.md#stack_reflectance`.
/// - Born, M.; Wolf, E., Principles of Optics; locator: missing; read: none; role: formula.
/// - Gap: named source not read (read: none) and no full derivation.
pub fn stack_reflectance<T: Float>(
    polarization: Polarization,
    ambient: T,
    layers: &[Layer<T>],
    substrate: Complex<T>,
    wavelength: T,
    angle: T,
) -> Result<T, Error> {
    amplitudes(polarization, ambient, layers, substrate, wavelength, angle)
        .and_then(|wave| value(wave.reflection.norm_sqr()))
}

/// Tells you how much of the light goes through a stack of layers. You need it to design filters
/// and windows.
///
/// The transmittance `T = |t|^2 f_s / f_0` of a coherent stack.
///
/// # Usage
///
/// Use this for transmitted power fraction; use [`stack_transmission`] to retain phase. Light entering an absorbing substrate counts as transmitted power.
/// `ambient` is a finite real index `> 0`. Layer and `substrate` indices are
/// dimensionless, with finite real part `> 0` and finite imaginary part `>= 0`.
/// Layer thicknesses are finite and `>= 0`; `wavelength` is finite and `> 0`, in
/// the same length unit. `angle` is finite, in radians from the normal, `0 <= angle < pi/2`.
/// Choose `S` or `P`; order `layers` from ambient to substrate. An empty slice gives
/// the bare interface. Do not mix length units or supply the angle in degrees.
///
/// # Errors
///
/// [`Error::InvalidInput`] for nonfinite or nonpositive `ambient` or `wavelength`;
/// for `layers` if an index violates the real/imaginary ranges above or a thickness
/// is nonfinite or negative; for `substrate` if its index violates those ranges;
/// or for nonfinite `angle` or `angle` outside `0 <= angle < pi/2`.
/// [`Error::NoValue`] if the incident normal energy flux is `<= 0`, or if `T` is
/// nonfinite (including a zero recursion denominator).
///
/// # Examples
///
/// ```
/// use ricemath_thinfilm::{Complex, Layer, Polarization, stack_transmittance};
/// // A lossless glass layer on glass, all lengths in nm, at normal incidence.
/// let layers = [Layer::new(Complex::new(1.5_f64, 0.0), 100.0)];
/// let result = stack_transmittance(
///     Polarization::S, 1.0, &layers, Complex::new(1.5, 0.0), 600.0, 0.0,
/// ).unwrap();
/// assert!((result - 0.96).abs() <= 16.0 * f64::EPSILON);
/// ```
///
/// # See also
///
/// [`stack_transmission`] gives amplitude; [`stack_reflectance`] gives reflected power;
/// [`stack_absorptance`] gives power absorbed in the layers.
///
/// # How it fits
///
/// Use it together with [`stack_reflectance`]. For one layer,
/// [`film_transmittance`](crate::film::film_transmittance) gives the same value. The missing part
/// is [`stack_absorptance`]. The method is explained in
/// [Transmittance](https://en.wikipedia.org/wiki/Transmittance).
///
/// # References
///
/// - Method: `docs/methods/stack.md#stack_transmittance`.
/// - Born, M.; Wolf, E., Principles of Optics; locator: missing; read: none; role: formula.
/// - Gap: named source not read (read: none) and no full derivation.
pub fn stack_transmittance<T: Float>(
    polarization: Polarization,
    ambient: T,
    layers: &[Layer<T>],
    substrate: Complex<T>,
    wavelength: T,
    angle: T,
) -> Result<T, Error> {
    let wave = amplitudes(polarization, ambient, layers, substrate, wavelength, angle)?;
    power_transmittance(
        polarization,
        wave.transmission,
        Complex::real(ambient),
        substrate,
        wave.tangential,
    )
}

/// Tells you how much of the light the layers absorb. You need it to find the heat in a coating or
/// the loss in a mirror.
///
/// The absorptance `A = (1 - R) - T` of a coherent stack.
///
/// # Usage
///
/// Use this for power absorbed in the layers; use [`stack_transmittance`] for power entering the substrate, including an absorbing substrate.
/// `ambient` is a finite real index `> 0`. Layer and `substrate` indices are
/// dimensionless, with finite real part `> 0` and finite imaginary part `>= 0`.
/// Layer thicknesses are finite and `>= 0`; `wavelength` is finite and `> 0`, in
/// the same length unit. `angle` is finite, in radians from the normal, `0 <= angle < pi/2`.
/// Choose `S` or `P`; order `layers` from ambient to substrate. An empty slice gives
/// the bare interface. Do not mix length units or supply the angle in degrees.
///
/// # Errors
///
/// [`Error::InvalidInput`] for nonfinite or nonpositive `ambient` or `wavelength`;
/// for `layers` if an index violates the real/imaginary ranges above or a thickness
/// is nonfinite or negative; for `substrate` if its index violates those ranges;
/// or for nonfinite `angle` or `angle` outside `0 <= angle < pi/2`.
/// [`Error::NoValue`] if the incident normal energy flux is `<= 0`, or if `T` or `A`
/// is nonfinite (including a zero recursion denominator).
///
/// # Examples
///
/// ```
/// use ricemath_thinfilm::{Complex, Layer, Polarization, stack_absorptance};
/// // A lossless glass layer on glass, all lengths in nm, at normal incidence.
/// let layers = [Layer::new(Complex::new(1.5_f64, 0.0), 100.0)];
/// let result = stack_absorptance(
///     Polarization::S, 1.0, &layers, Complex::new(1.5, 0.0), 600.0, 0.0,
/// ).unwrap();
/// assert!(result.abs() <= 16.0 * f64::EPSILON);
/// ```
///
/// # See also
///
/// [`stack_reflectance`] gives reflected power; [`stack_transmittance`] gives power
/// entering the substrate; [`stack_reflection`] retains reflected phase.
///
/// # How it fits
///
/// It needs the same power values as [`stack_reflectance`] and [`stack_transmittance`]. Use it to
/// find the heat in a coating or the loss in a mirror. The method is explained in [Absorption
/// (electromagnetic
/// radiation)](https://en.wikipedia.org/wiki/Absorption_%28electromagnetic_radiation%29).
///
/// # References
///
/// - Method: `docs/methods/stack.md#stack_absorptance`.
pub fn stack_absorptance<T: Float>(
    polarization: Polarization,
    ambient: T,
    layers: &[Layer<T>],
    substrate: Complex<T>,
    wavelength: T,
    angle: T,
) -> Result<T, Error> {
    let wave = amplitudes(polarization, ambient, layers, substrate, wavelength, angle)?;
    let reflectance = wave.reflection.norm_sqr();
    let transmittance = power_transmittance(
        polarization,
        wave.transmission,
        Complex::real(ambient),
        substrate,
        wave.tangential,
    )?;
    value((T::ONE - reflectance) - transmittance)
}

/// Net normal Poynting flux of the forward wave `f` and backward wave `b`, not yet normalized.
fn net_flux<T: Float>(
    polarization: Polarization,
    n: Complex<T>,
    q: Complex<T>,
    f: Complex<T>,
    b: Complex<T>,
) -> T {
    let waves = f.norm_sqr() - b.norm_sqr();
    let cross = (b * f.conj()).im;
    match polarization {
        Polarization::S => q.re * waves + T::TWO * (q.im * cross),
        Polarization::P => {
            let w = (n * q.conj()) / n.conj();
            w.re * waves - T::TWO * (w.im * cross)
        }
    }
}

/// The absorptance `A_j` of `layers[layer]`: the net normal Poynting flux at its top less that
/// at its bottom, over the incident flux. In an absorbing medium the flux of the forward and
/// backward amplitudes `f`, `b` has a cross term: `s`: `Re q (|f|^2 - |b|^2) + 2 Im q Im(b
/// conj(f))`; `p`: `Re w (|f|^2 - |b|^2) - 2 Im w Im(b conj(f))`, `w = N conj(q) / conj(N)`.
/// The other arguments are those of [`stack_absorptance`]. Time grows with the layer count.
///
/// # Usage
/// Select a layer by its zero-based index; use one length unit and angles in radians.
///
/// # Errors
///
/// [`Error::InvalidInput`] as [`stack_absorptance`], then `"layer"` when
/// `layer >= layers.len()`. [`Error::NoValue`] when the incident wave carries no normal energy
/// flux, or when `A_j` is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_thinfilm::{Complex, Layer, Polarization, stack::stack_layer_absorptance};
/// // A lossless layer absorbs nothing.
/// let layers = [Layer::new(Complex::new(1.38_f64, 0.0), 99.6)];
/// let glass = Complex::new(1.5, 0.0);
/// let a = stack_layer_absorptance(Polarization::S, 1.0, &layers, glass, 550.0, 0.0, 0);
/// assert!(a.unwrap().abs() < 1e-15);
/// ```
///
/// # See also
/// [`stack_absorptance`].
///
/// # References
///
/// - Method: `docs/methods/stack.md#stack_layer_absorptance`.
pub fn stack_layer_absorptance<T: Float>(
    polarization: Polarization,
    ambient: T,
    layers: &[Layer<T>],
    substrate: Complex<T>,
    wavelength: T,
    angle: T,
    layer: usize,
) -> Result<T, Error> {
    let zero = Complex::real(T::ZERO);
    // x, g, e1 of the layer and the forward amplitude at its top.
    let (mut carried, mut below, mut phase, mut top) = (zero, zero, zero, zero);
    let wave = recursion(
        polarization,
        ambient,
        layers,
        substrate,
        wavelength,
        angle,
        |j, [g, e1, x, t, den]| {
            if j == layer {
                (carried, below, phase, top) = (x, g, e1, t / den);
            } else if j < layer {
                top = top * ((t * e1) / den);
            }
        },
    )?;
    let n = layers
        .get(layer)
        .ok_or_else(|| invalid("layer", "must be less than the number of layers"))?
        .index;
    let incident = Complex::real(ambient);
    let incoming = flux(polarization, incident, q_of(incident, wave.tangential));
    if incoming <= T::ZERO {
        return Err(no_value("no energy flux in the incident medium"));
    }
    let q = q_of(n, wave.tangential);
    let bottom = top * phase;
    let enters = net_flux(polarization, n, q, top, carried * top) / incoming;
    let leaves = net_flux(polarization, n, q, bottom, below * bottom) / incoming;
    value(enters - leaves)
}

/// The absorptance of every layer: `out[j]` is [`stack_layer_absorptance`] of layer `j`, bit
/// for bit. Nothing is allocated; time grows with the square of the layer count.
///
/// # Usage
/// Provide one output element per layer; use one length unit and angles in radians.
///
/// # Errors
///
/// [`Error::InvalidInput`] as [`stack_absorptance`], then `"out"` when
/// `out.len() != layers.len()`. [`Error::NoValue`] as [`stack_layer_absorptance`]; `out` may
/// then be partly written.
///
/// # Examples
///
/// ```
/// use ricemath_thinfilm::{Complex, Layer, Polarization, stack::stack_layer_absorptances};
/// let layers = [Layer::new(Complex::new(0.97_f64, 1.87), 20.0)];
/// let (glass, mut out) = (Complex::new(1.5, 0.0), [0.0]);
/// stack_layer_absorptances(Polarization::P, 1.0, &layers, glass, 550.0, 0.3, &mut out).unwrap();
/// assert!(out[0] > 0.0 && out[0] < 1.0);
/// ```
///
/// # See also
/// [`stack_layer_absorptance`].
///
/// # References
///
/// - Method: `docs/methods/stack.md#stack_layer_absorptances`.
pub fn stack_layer_absorptances<T: Float>(
    polarization: Polarization,
    ambient: T,
    layers: &[Layer<T>],
    substrate: Complex<T>,
    wavelength: T,
    angle: T,
    out: &mut [T],
) -> Result<(), Error> {
    amplitudes(polarization, ambient, layers, substrate, wavelength, angle)?;
    if out.len() != layers.len() {
        return Err(invalid("out", "must have one element for each layer"));
    }
    let one = |j| {
        stack_layer_absorptance(
            polarization,
            ambient,
            layers,
            substrate,
            wavelength,
            angle,
            j,
        )
    };
    for (j, element) in out.iter_mut().enumerate() {
        *element = one(j)?;
    }
    Ok(())
}

/// Flux and its negative depth derivative from the layer amplitudes.
fn profile<T: Float>(
    polarization: Polarization,
    ambient: T,
    layers: &[Layer<T>],
    substrate: Complex<T>,
    position: (T, T, usize, T),
) -> Result<(T, T), Error> {
    let (wavelength, angle, layer, depth) = position;
    let zero = Complex::real(T::ZERO);
    // Bottom reflection, propagation phase and layer-top forward amplitude.
    let (mut below, mut phase, mut top) = (zero, zero, zero);
    let wave = recursion(
        polarization,
        ambient,
        layers,
        substrate,
        wavelength,
        angle,
        |j, [g, e1, _, t, den]| {
            if j == layer {
                (below, phase, top) = (g, e1, t / den);
            } else if j < layer {
                top = top * ((t * e1) / den);
            }
        },
    )?;
    let selected = layers
        .get(layer)
        .ok_or_else(|| invalid("layer", "must be less than the number of layers"))?;
    check_finite("depth", depth)?;
    if depth < T::ZERO || depth > selected.thickness {
        return Err(invalid("depth", "must lie within the layer"));
    }
    let n = selected.index;
    let incident = Complex::real(ambient);
    let incoming = flux(polarization, incident, q_of(incident, wave.tangential));
    if incoming <= T::ZERO {
        return Err(no_value("no energy flux in the incident medium"));
    }
    let q = q_of(n, wave.tangential);
    let k = q.scale((T::PI * T::TWO) / wavelength);
    let forward = top * k.scale(depth).cis();
    // Propagate the reflected wave from the bottom, avoiding a growing exponential.
    let backward = (below * (top * phase)) * k.scale(selected.thickness - depth).cis();
    let w = match polarization {
        Polarization::S => q,
        Polarization::P => (n * q.conj()) / n.conj(),
    };
    let cross = (backward * forward.conj()).re;
    let interference = (T::TWO * T::TWO) * k.re * w.im * cross;
    let base = T::TWO * k.im * w.re * (forward.norm_sqr() + backward.norm_sqr());
    let density = match polarization {
        Polarization::S => base + interference,
        Polarization::P => base - interference,
    } / incoming;
    Ok((
        net_flux(polarization, n, q, forward, backward) / incoming,
        density,
    ))
}

/// Net normal Poynting flux divided by incident flux.
/// # Usage
/// Measure depth from layer top in the thickness unit; angle is in radians.
/// # Errors
/// As [`stack_layer_absorptance`]; invalid depth outside [0, thickness] or nonfinite.
/// # Examples
/// ```
/// use ricemath_thinfilm::{Complex, Layer, Polarization, stack::stack_flux_at};
/// let layers = [Layer::new(Complex::new(1.5_f64, 0.0), 100.0)];
/// let result = stack_flux_at(Polarization::S, 1.0, &layers,
///     Complex::new(1.5, 0.0), 550.0, 0.0, 0, 50.0).unwrap();
/// assert!(result.is_finite());
/// ```
/// # See also
/// [`stack_absorption_density`].
///
/// # References
///
/// - Method: `docs/methods/stack.md#stack_flux_at`.
pub fn stack_flux_at<T: Float>(
    polarization: Polarization,
    ambient: T,
    layers: &[Layer<T>],
    substrate: Complex<T>,
    wavelength: T,
    angle: T,
    layer: usize,
    depth: T,
) -> Result<T, Error> {
    let position = (wavelength, angle, layer, depth);
    profile(polarization, ambient, layers, substrate, position).and_then(|result| value(result.0))
}

/// Absorbed power density per caller length unit, divided by incident flux.
/// # Usage
/// Measure depth from layer top in the thickness unit; angle is in radians.
/// # Errors
/// As [`stack_layer_absorptance`]; invalid depth outside [0, thickness] or nonfinite.
/// # Examples
/// ```
/// use ricemath_thinfilm::{Complex, Layer, Polarization, stack::stack_absorption_density};
/// let layers = [Layer::new(Complex::new(1.5_f64, 0.0), 100.0)];
/// let result = stack_absorption_density(Polarization::S, 1.0, &layers,
///     Complex::new(1.5, 0.0), 550.0, 0.0, 0, 50.0).unwrap();
/// assert!(result.is_finite());
/// ```
/// # See also
/// [`stack_flux_at`].
///
/// # References
///
/// - Method: `docs/methods/stack.md#stack_absorption_density`.
/// - Gap: closed form not derived from the flux; no source.
pub fn stack_absorption_density<T: Float>(
    polarization: Polarization,
    ambient: T,
    layers: &[Layer<T>],
    substrate: Complex<T>,
    wavelength: T,
    angle: T,
    layer: usize,
    depth: T,
) -> Result<T, Error> {
    let position = (wavelength, angle, layer, depth);
    profile(polarization, ambient, layers, substrate, position).and_then(|result| value(result.1))
}
