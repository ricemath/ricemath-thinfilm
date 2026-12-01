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
//!
//! Absorptance of layer `j`: with the electric field amplitudes `f` (forward) and `b`
//! (backward) at a depth in the layer, the net normal Poynting flux is proportional to
//!
//! ```text
//! s:  Re q (|f|^2 - |b|^2) + 2 Im q Im(b conj(f))
//! p:  Re w (|f|^2 - |b|^2) - 2 Im w Im(b conj(f)),   w = N conj(q) / conj(N)
//! ```
//!
//! The second term is the cross term of the two waves; it is 0 for real `q` and real `N`.
//! With `a` the forward amplitude at the top of layer `j` (the product of `t_i / den_i` for
//! `i <= j` and of `e1_i` for `i < j`), the top has `f = a`, `b = x a` and the bottom has
//! `f = a e1`, `b = g a e1`. `F` is the flux over the incident flux and
//! `A_j = F_top - F_bottom`.

use crate::complex::Complex;
use crate::error::{
    Error, check_finite, check_index, check_non_negative, check_positive, invalid, no_value,
    value, value_complex,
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

/// The quantities of one layer in one step of the recursion.
struct Step<T: Float> {
    /// `g` of the stack below the layer, at its bottom.
    below: Complex<T>,
    /// `e1`, `x = g e2`, `t_j` and `den` of the module doc.
    phase: Complex<T>,
    carried: Complex<T>,
    crossing: Complex<T>,
    denominator: Complex<T>,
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
        |_, _| {},
    )
}

/// The Airy recursion. Checks every input before any optical calculation, then gives `visit`
/// each layer number and its [`Step`], from the last layer to the first.
fn recursion<T: Float>(
    polarization: Polarization,
    ambient: T,
    layers: &[Layer<T>],
    substrate: Complex<T>,
    wavelength: T,
    angle: T,
    mut visit: impl FnMut(usize, Step<T>),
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
        let step = Step {
            below: reflection,
            phase,
            carried,
            crossing,
            denominator,
        };
        visit(j, step);
        reflection = (incoming + carried) / denominator;
        transmission = ((crossing * transmission) * phase) / denominator;
    }
    Ok(Amplitudes {
        reflection,
        transmission,
        tangential,
    })
}

/// The amplitude reflection coefficient `r` of a coherent stack.
///
/// The coefficient has no unit. It is `g` of the Airy recursion in the module doc, run from
/// the substrate up:
/// `g = (r_j + g exp(2 i beta_j)) / (1 + r_j g exp(2 i beta_j))`.
/// `layers[0]` is next to the ambient medium. An empty slice is the Fresnel coefficient of the
/// bare interface. The thickness and `wavelength` are in one length unit of the caller.
/// `angle` is in radians from the normal. `ambient` and the indices have no unit.
///
/// `ambient` must be finite and greater than 0. Each layer index must be valid (real part
/// finite and greater than 0, imaginary part finite and at least 0) and each thickness finite
/// and at least 0. `substrate` must be a valid index. `wavelength` must be finite and greater
/// than 0. `angle` must be finite and satisfy `0 <= angle < pi/2`.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"ambient"`, `"layers"`, `"substrate"`, `"wavelength"` or `"angle"`
/// when that argument fails the rule above. [`Error::NoValue`] when `r` is not finite.
///
/// # Example
///
/// ```
/// use ricemath_thinfilm::{Complex, Polarization};
/// // Equal indices and no layers: the reflection coefficient is exactly 0.
/// let r = ricemath_thinfilm::stack::stack_reflection(
///     Polarization::S,
///     1.5_f64,
///     &[],
///     Complex::new(1.5, 0.0),
///     550.0,
///     0.0,
/// )
/// .unwrap();
/// assert!(r.re.abs() == 0.0 && r.im.abs() == 0.0);
/// ```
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

/// The amplitude transmission coefficient `t` of a coherent stack.
///
/// The coefficient has no unit. It is `tau` of the Airy recursion in the module doc:
/// `tau = t_j tau exp(i beta_j) / (1 + r_j g exp(2 i beta_j))`.
/// The thickness and `wavelength` are in one length unit of the caller. `angle` is in radians
/// from the normal. `ambient` and the indices have no unit. An empty slice is the Fresnel
/// transmission coefficient of the bare interface.
///
/// `ambient` must be finite and greater than 0. Each layer index must be valid and each
/// thickness finite and at least 0. `substrate` must be a valid index. `wavelength` must be
/// finite and greater than 0. `angle` must be finite and satisfy `0 <= angle < pi/2`.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"ambient"`, `"layers"`, `"substrate"`, `"wavelength"` or `"angle"`
/// when that argument fails the rule above. [`Error::NoValue`] when `t` is not finite.
///
/// # Example
///
/// ```
/// use ricemath_thinfilm::{Complex, Polarization};
/// // Equal indices and no layers: the transmission coefficient is exactly 1.
/// let t = ricemath_thinfilm::stack::stack_transmission(
///     Polarization::S,
///     1.5_f64,
///     &[],
///     Complex::new(1.5, 0.0),
///     550.0,
///     0.0,
/// )
/// .unwrap();
/// assert!(t.re.abs() == 1.0 && t.im.abs() == 0.0);
/// ```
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

/// The reflectance `R = |r|^2` of a coherent stack.
///
/// `R` is the fraction of the incident power that the stack reflects. It has no unit and is
/// `|r|^2`, with `r` the amplitude reflection coefficient of [`stack_reflection`]. The
/// thickness and `wavelength` are in one length unit of the caller. `angle` is in radians
/// from the normal. `ambient` and the indices have no unit.
///
/// `ambient` must be finite and greater than 0. Each layer index must be valid and each
/// thickness finite and at least 0. `substrate` must be a valid index. `wavelength` must be
/// finite and greater than 0. `angle` must be finite and satisfy `0 <= angle < pi/2`.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"ambient"`, `"layers"`, `"substrate"`, `"wavelength"` or `"angle"`
/// when that argument fails the rule above. [`Error::NoValue`] when `R` is not finite.
///
/// # Example
///
/// ```
/// use ricemath_thinfilm::{Complex, Polarization};
/// // Equal indices and no layers: the reflectance is exactly 0.
/// let r = ricemath_thinfilm::stack::stack_reflectance(
///     Polarization::S,
///     1.5_f64,
///     &[],
///     Complex::new(1.5, 0.0),
///     550.0,
///     0.0,
/// )
/// .unwrap();
/// assert!(r.abs() == 0.0);
/// ```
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

/// The transmittance `T = |t|^2 f_s / f_0` of a coherent stack.
///
/// `T` is the ratio of the normal energy flux in the substrate to the normal energy flux in
/// the ambient medium. It has no unit. `f` is `Re q` for `s` and `Re(N conj(q) / conj(N))`
/// for `p`, the same factors as the interface module. Light that enters an absorbing substrate
/// counts in `T`. The thickness and `wavelength` are in one length unit of the caller.
/// `angle` is in radians from the normal. `ambient` and the indices have no unit.
///
/// `ambient` must be finite and greater than 0. Each layer index must be valid and each
/// thickness finite and at least 0. `substrate` must be a valid index. `wavelength` must be
/// finite and greater than 0. `angle` must be finite and satisfy `0 <= angle < pi/2`.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"ambient"`, `"layers"`, `"substrate"`, `"wavelength"` or `"angle"`
/// when that argument fails the rule above. [`Error::NoValue`] when the incident wave carries
/// no normal energy flux, or when `T` is not finite.
///
/// # Example
///
/// ```
/// use ricemath_thinfilm::{Complex, Polarization};
/// // Equal indices and no layers: the transmittance is exactly 1.
/// let t = ricemath_thinfilm::stack::stack_transmittance(
///     Polarization::S,
///     1.5_f64,
///     &[],
///     Complex::new(1.5, 0.0),
///     550.0,
///     0.0,
/// )
/// .unwrap();
/// assert!(t.abs() == 1.0);
/// ```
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

/// The absorptance `A = (1 - R) - T` of a coherent stack.
///
/// `A` is the fraction of the incident power absorbed in the layers. It has no unit. `R` is
/// the reflectance and `T` is the transmittance, so light that enters an absorbing substrate
/// is not counted here. The thickness and `wavelength` are in one length unit of the caller.
/// `angle` is in radians from the normal. `ambient` and the indices have no unit.
///
/// `ambient` must be finite and greater than 0. Each layer index must be valid and each
/// thickness finite and at least 0. `substrate` must be a valid index. `wavelength` must be
/// finite and greater than 0. `angle` must be finite and satisfy `0 <= angle < pi/2`.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"ambient"`, `"layers"`, `"substrate"`, `"wavelength"` or `"angle"`
/// when that argument fails the rule above. [`Error::NoValue`] when `T` has no value, or when
/// `A` is not finite.
///
/// # Example
///
/// ```
/// use ricemath_thinfilm::{Complex, Polarization};
/// // Equal indices and no layers: nothing is absorbed, so A is exactly 0.
/// let a = ricemath_thinfilm::stack::stack_absorptance(
///     Polarization::S,
///     1.5_f64,
///     &[],
///     Complex::new(1.5, 0.0),
///     550.0,
///     0.0,
/// )
/// .unwrap();
/// assert!(a.abs() == 0.0);
/// ```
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

/// The net normal Poynting flux of the forward wave `f` and the backward wave `b` in a medium
/// of index `n` and normal index `q` (the forms of the module doc, not yet normalized).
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

/// The absorptance `A_j` of one layer of a coherent stack.
///
/// `A_j` is the fraction of the incident power absorbed in `layers[layer]`: the net normal
/// Poynting flux at the top of the layer less that at its bottom, over the incident flux. In
/// an absorbing medium the flux has a cross term of the forward and backward waves:
/// `Re q (|f|^2 - |b|^2) + 2 Im q Im(b conj(f))` for `s`, and
/// `Re w (|f|^2 - |b|^2) - 2 Im w Im(b conj(f))` with `w = N conj(q) / conj(N)` for `p`.
/// The arguments and their units are those of [`stack_absorptance`]; `layer` counts from 0 at
/// the ambient side. The time grows with the number of layers.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"ambient"`, `"layers"`, `"substrate"`, `"wavelength"` or `"angle"`
/// as [`stack_absorptance`], then `"layer"` when `layer >= layers.len()`.
/// [`Error::NoValue`] when the incident wave carries no normal energy flux, or when `A_j` is
/// not finite.
///
/// # Examples
///
/// ```
/// use ricemath_thinfilm::{Complex, Layer, Polarization};
/// // A lossless layer absorbs nothing.
/// let layers = [Layer::new(Complex::new(1.38_f64, 0.0), 99.6)];
/// let a = ricemath_thinfilm::stack::stack_layer_absorptance(
///     Polarization::S,
///     1.0,
///     &layers,
///     Complex::new(1.5, 0.0),
///     550.0,
///     0.0,
///     0,
/// )
/// .unwrap();
/// assert!(a.abs() < 1e-15);
/// ```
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
    // x, g, e1 of the layer and the forward amplitude a at its top.
    let (mut carried, mut below, mut phase, mut top) = (zero, zero, zero, zero);
    let wave = recursion(
        polarization,
        ambient,
        layers,
        substrate,
        wavelength,
        angle,
        |j, step| {
            if j == layer {
                (carried, below, phase) = (step.carried, step.below, step.phase);
                top = step.crossing / step.denominator;
            } else if j < layer {
                top = top * ((step.crossing * step.phase) / step.denominator);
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

/// The absorptance of every layer of a coherent stack, into `out`.
///
/// `out[j]` is [`stack_layer_absorptance`] of layer `j`, bit for bit. Nothing is allocated;
/// the time grows with the square of the number of layers.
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
/// use ricemath_thinfilm::{Complex, Layer, Polarization};
/// let layers = [Layer::new(Complex::new(0.97_f64, 1.87), 20.0)];
/// let mut out = [0.0];
/// ricemath_thinfilm::stack::stack_layer_absorptances(
///     Polarization::P,
///     1.0,
///     &layers,
///     Complex::new(1.5, 0.0),
///     550.0,
///     0.3,
///     &mut out,
/// )
/// .unwrap();
/// assert!(out[0] > 0.0 && out[0] < 1.0);
/// ```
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
    for (j, element) in out.iter_mut().enumerate() {
        *element = stack_layer_absorptance(
            polarization,
            ambient,
            layers,
            substrate,
            wavelength,
            angle,
            j,
        )?;
    }
    Ok(())
}
