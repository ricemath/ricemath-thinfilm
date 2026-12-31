//! Incoherent layers: the internal transmittance of a thick layer, the incoherent sum of the
//! multiple reflections between two surfaces, and the reflectance and transmittance of a bare
//! thick slab (no interference, for example a glass plate or a wafer under broad-band light).
//!
//! `internal_transmittance` is the fraction of the energy flux that crosses the layer once,
//! `|e^(i beta)|^2 = exp(-4 pi d Im(q) / lambda)`, with `q` the normal index of
//! [`crate::interface`]. The cascade sums the intensities of the multiple reflections between a
//! front surface (reflectance `Rf` and transmittance `Tf` from outside, `Rf'` and `Tf'` from
//! inside) and a back surface (`Rb`, `Tb` from inside) with the internal transmittance `a`:
//! `R = Rf + Tf Tf' Rb a^2 / (1 - Rf' Rb a^2)`, `T = Tf Tb a / (1 - Rf' Rb a^2)`. A slab is
//! that cascade of its two bare interfaces: from the lossless ambient into the slab, from the
//! slab back into the ambient, and from the slab into the lossless exit medium.
//!
//! Inputs are checked first, in the order of the arguments. A cascade argument that is not
//! finite and in `[0, 1]` is [`Error::InvalidInput`] with its name.
//!
//! Method (the tolerance factors of the fixture rows were measured for this operation order,
//! `tools/oracle/mirror.py`):
//!
//! ```text
//! internal:  q = q_of(layer.index, xi);  x = ((T::PI * (T::TWO * T::TWO)) * (d / wavelength)) * q.im;  exp(-x)
//! cascade R: a2 = a * a;  den = T::ONE - (rfb * rb) * a2;  rf + ((tf * tfb) * (rb * a2)) / den
//! cascade T: den = T::ONE - (rfb * rb) * (a * a);  ((tf * tb) * a) / den
//! slab:      xi = ambient * angle.sin();  n0 = Complex::real(ambient);  ne = Complex::real(exit)
//!            rf = coefficients(p, n0, slab.index, xi).0.norm_sqr()
//!            tf = power_transmittance(p, coefficients(p, n0, slab.index, xi).1, n0, slab.index, xi)
//!            rfb, tfb: the same from slab.index into n0;  rb, tb: from slab.index into ne
//!            a = the internal transmittance of the slab at xi;  then the cascade above
//! ```

use crate::complex::Complex;
use crate::error::{
    Error, check_finite, check_index, check_non_negative, check_positive, invalid, no_value, value,
};
use crate::float::Float;
use crate::interface::{coefficients, power_transmittance, q_of};
use crate::types::{Layer, Polarization};

/// `layer` has a valid index and a thickness that is finite and at least 0.
fn check_layer<T: Float>(name: &'static str, layer: Layer<T>) -> Result<(), Error> {
    check_index(name, layer.index)?;
    check_non_negative(name, layer.thickness)
}

/// `angle` is finite and `0 <= angle < pi/2`.
fn check_angle<T: Float>(angle: T) -> Result<(), Error> {
    check_finite("angle", angle)?;
    if angle >= T::ZERO && angle < T::PI * T::HALF {
        Ok(())
    } else {
        Err(invalid("angle", "must be at least 0 and less than pi/2"))
    }
}

/// A cascade argument: finite and in `[0, 1]`.
fn check_unit<T: Float>(name: &'static str, number: T) -> Result<(), Error> {
    check_finite(name, number)?;
    if number >= T::ZERO && number <= T::ONE {
        Ok(())
    } else {
        Err(invalid(name, "must be in [0, 1]"))
    }
}

/// The slab arguments except the polarization, in signature order.
fn check_slab<T: Float>(
    ambient: T,
    slab: Layer<T>,
    exit: T,
    wavelength: T,
    angle: T,
) -> Result<(), Error> {
    check_positive("ambient", ambient)?;
    check_layer("slab", slab)?;
    check_positive("exit", exit)?;
    check_positive("wavelength", wavelength)?;
    check_angle(angle)
}

/// `exp(-4 pi d Im(q) / wavelength)` with inputs already checked.
fn internal_of<T: Float>(
    index: Complex<T>,
    thickness: T,
    xi: T,
    wavelength: T,
) -> Result<T, Error> {
    let q = q_of(index, xi);
    let x = ((T::PI * (T::TWO * T::TWO)) * (thickness / wavelength)) * q.im;
    value((-x).exp())
}

/// Cascade reflectance with inputs already checked (module-doc operation order).
fn cascade_reflectance_of<T: Float>(
    front_reflectance: T,
    front_transmittance: T,
    front_reflectance_back: T,
    front_transmittance_back: T,
    back_reflectance: T,
    internal: T,
) -> Result<T, Error> {
    let a2 = internal * internal;
    let den = T::ONE - (front_reflectance_back * back_reflectance) * a2;
    if den > T::ZERO {
        value(
            front_reflectance
                + ((front_transmittance * front_transmittance_back) * (back_reflectance * a2))
                    / den,
        )
    } else {
        Err(no_value("the reflection series does not converge"))
    }
}

/// Cascade transmittance with inputs already checked (module-doc operation order).
fn cascade_transmittance_of<T: Float>(
    front_transmittance: T,
    front_reflectance_back: T,
    back_reflectance: T,
    back_transmittance: T,
    internal: T,
) -> Result<T, Error> {
    let den = T::ONE - (front_reflectance_back * back_reflectance) * (internal * internal);
    if den > T::ZERO {
        value(((front_transmittance * back_transmittance) * internal) / den)
    } else {
        Err(no_value("the reflection series does not converge"))
    }
}

/// Reflectance and transmittance of one bare interface, calling `coefficients` twice as the
/// module doc writes them.
fn bare_interface<T: Float>(
    polarization: Polarization,
    incident: Complex<T>,
    transmitted: Complex<T>,
    xi: T,
) -> Result<(T, T), Error> {
    let reflectance = coefficients(polarization, incident, transmitted, xi)
        .0
        .norm_sqr();
    let transmittance = power_transmittance(
        polarization,
        coefficients(polarization, incident, transmitted, xi).1,
        incident,
        transmitted,
        xi,
    )?;
    Ok((reflectance, transmittance))
}

/// The seven cascade inputs of a bare slab, in the operation order of the module doc.
struct SlabTerms<T> {
    front_reflectance: T,
    front_transmittance: T,
    front_reflectance_back: T,
    front_transmittance_back: T,
    back_reflectance: T,
    back_transmittance: T,
    internal: T,
}

/// The cascade inputs of a slab whose inputs are already checked.
fn slab_terms<T: Float>(
    polarization: Polarization,
    ambient: T,
    slab: Layer<T>,
    exit: T,
    wavelength: T,
    angle: T,
) -> Result<SlabTerms<T>, Error> {
    let xi = ambient * angle.sin();
    let n0 = Complex::real(ambient);
    let ne = Complex::real(exit);
    let (front_reflectance, front_transmittance) =
        bare_interface(polarization, n0, slab.index, xi)?;
    let (front_reflectance_back, front_transmittance_back) =
        bare_interface(polarization, slab.index, n0, xi)?;
    let (back_reflectance, back_transmittance) = bare_interface(polarization, slab.index, ne, xi)?;
    let internal = internal_of(slab.index, slab.thickness, xi, wavelength)?;
    Ok(SlabTerms {
        front_reflectance,
        front_transmittance,
        front_reflectance_back,
        front_transmittance_back,
        back_reflectance,
        back_transmittance,
        internal,
    })
}

/// Tells you what share of the light power crosses a layer once, with no boundary loss. You need it
/// to find how much a thick absorbing plate dims the light.
///
/// The internal transmittance of one crossing of a thick layer.
///
/// # Usage
///
/// Compute the dimensionless flux fraction surviving one pass through a layer,
/// `exp(-4 pi d Im(q) / wavelength)`. Use [`slab_transmittance`] to include bare surfaces.
/// `layer.index = n + i k` has finite `n > 0`, `k >= 0`; thickness is finite and
/// nonnegative. `wavelength` is finite and positive, in the same length unit as thickness.
/// `tangential_index = n0 sin(theta0)` is dimensionless, finite and nonnegative.
/// Pass the tangential index, not an angle. This factor excludes interface losses;
/// a lossless propagating layer has internal transmittance 1.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"layer"` when the index is not valid or the thickness is not finite
/// and at least 0; `"tangential_index"` when it is not finite and at least 0; `"wavelength"`
/// when it is not finite and greater than 0. [`Error::NoValue`] when the result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_thinfilm::internal_transmittance;
/// use ricemath_thinfilm::{Complex, Layer};
/// // A lossless layer (imaginary index 0) at normal incidence transmits all of the flux.
/// let layer = Layer::new(Complex::new(1.5_f64, 0.0), 1_000.0);
/// let a = internal_transmittance(layer, 0.0, 550.0).unwrap();
/// assert_eq!(a.to_bits(), 1.0_f64.to_bits());
/// ```
///
/// # See also
///
/// - [`normal_index`](crate::normal_index): normal propagation index q.
/// - [`cascade_transmittance`]: include two surface coefficients.
/// - [`slab_transmittance`]: include bare surfaces from indices.
///
/// # How it fits
///
/// Use it as the `internal` input of [`cascade_reflectance`] and [`cascade_transmittance`].
/// [`slab_reflectance`] and [`slab_transmittance`] call it for you. The method is explained in
/// [Beer–Lambert law](https://en.wikipedia.org/wiki/Beer%E2%80%93Lambert_law).
///
/// # References
///
/// - Method: `docs/methods/incoherent.md#internal_transmittance`.
/// - Born, M.; Wolf, E., Principles of Optics; locator: missing; read: none; role: see-also.
pub fn internal_transmittance<T: Float>(
    layer: Layer<T>,
    tangential_index: T,
    wavelength: T,
) -> Result<T, Error> {
    check_layer("layer", layer)?;
    check_non_negative("tangential_index", tangential_index)?;
    check_positive("wavelength", wavelength)?;
    internal_of(layer.index, layer.thickness, tangential_index, wavelength)
}

/// Tells you the total reflection of a thick layer when you know the values of its two surfaces.
/// You need it when you work with surface values that you measured.
///
/// The incoherent reflectance of a front surface, a back surface and the layer between them.
///
/// # Usage
///
/// Sum incoherent multiple reflections between two surfaces; use [`slab_reflectance`]
/// for a bare slab whose surface coefficients should be computed from indices.
/// All arguments are dimensionless energy-flux fractions, finite and in `[0, 1]`.
/// `front_reflectance` and `front_transmittance` are seen from outside;
/// `front_reflectance_back` and `front_transmittance_back` are seen from inside.
/// `back_reflectance` is seen from inside; `internal` is the one-pass layer transmittance.
/// Do not pass field amplitudes or interchange the front surface's two directions.
/// The series requires `front_reflectance_back * back_reflectance * internal^2 < 1`.
///
/// # Errors
///
/// [`Error::InvalidInput`] with the name of the first argument that is not finite and in
/// `[0, 1]`. [`Error::NoValue`] when `1 - Rf' Rb a^2 <= 0` (the series does not converge) or
/// the result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_thinfilm::cascade_reflectance;
/// // No flux returns through the layer (`a = 0`): the reflectance is the front reflectance.
/// let r =
///     cascade_reflectance(0.25_f64, 0.5, 0.25, 0.5, 0.25, 0.0)
///         .unwrap();
/// assert_eq!(r.to_bits(), 0.25_f64.to_bits());
/// ```
///
/// # See also
///
/// - [`cascade_transmittance`]: transmitted flux of the cascade.
/// - [`internal_transmittance`]: one-pass attenuation factor.
/// - [`slab_reflectance`]: bare slab from indices.
///
/// # How it fits
///
/// Take the surface values from [`interface_reflectance`](crate::interface::interface_reflectance)
/// and [`interface_transmittance`](crate::interface::interface_transmittance), and `internal` from
/// [`internal_transmittance`]. [`slab_reflectance`] does all these steps for a bare plate. The
/// matching transmitted power is [`cascade_transmittance`]. The method is explained in [Coherence
/// (physics)](https://en.wikipedia.org/wiki/Coherence_%28physics%29).
///
/// # References
///
/// - Method: `docs/methods/incoherent.md#cascade_reflectance`.
pub fn cascade_reflectance<T: Float>(
    front_reflectance: T,
    front_transmittance: T,
    front_reflectance_back: T,
    front_transmittance_back: T,
    back_reflectance: T,
    internal: T,
) -> Result<T, Error> {
    check_unit("front_reflectance", front_reflectance)?;
    check_unit("front_transmittance", front_transmittance)?;
    check_unit("front_reflectance_back", front_reflectance_back)?;
    check_unit("front_transmittance_back", front_transmittance_back)?;
    check_unit("back_reflectance", back_reflectance)?;
    check_unit("internal", internal)?;
    cascade_reflectance_of(
        front_reflectance,
        front_transmittance,
        front_reflectance_back,
        front_transmittance_back,
        back_reflectance,
        internal,
    )
}

/// Tells you the total light that goes through a thick layer when you know the values of its two
/// surfaces. You need it when you work with surface values that you measured.
///
/// The incoherent transmittance of a front surface, a back surface and the layer between them.
///
/// # Usage
///
/// Sum incoherent transmitted flux; use [`slab_transmittance`] for a bare slab
/// whose surface coefficients should be computed from indices.
/// All arguments are dimensionless energy-flux fractions, finite and in `[0, 1]`.
/// `front_transmittance` is seen from outside; `front_reflectance_back` is seen from inside.
/// `back_reflectance` and `back_transmittance` are seen from inside the layer;
/// `internal` is its one-pass transmittance. Do not pass field amplitudes.
/// Do not substitute the front reflectance seen from outside for its reverse value.
/// The series requires `front_reflectance_back * back_reflectance * internal^2 < 1`.
///
/// # Errors
///
/// [`Error::InvalidInput`] with the name of the first argument that is not finite and in
/// `[0, 1]`. [`Error::NoValue`] when `1 - Rf' Rb a^2 <= 0` (the series does not converge) or
/// the result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_thinfilm::cascade_transmittance;
/// // The back surface does not reflect: `T = Tf Tb a = 0.125`.
/// let t = cascade_transmittance(0.5_f64, 0.25, 0.0, 0.5, 0.5).unwrap();
/// assert_eq!(t.to_bits(), 0.125_f64.to_bits());
/// ```
///
/// # See also
///
/// - [`cascade_reflectance`]: reflected flux of the cascade.
/// - [`internal_transmittance`]: one-pass attenuation factor.
/// - [`slab_transmittance`]: bare slab from indices.
///
/// # How it fits
///
/// Take the surface values from [`interface_reflectance`](crate::interface::interface_reflectance)
/// and [`interface_transmittance`](crate::interface::interface_transmittance), and `internal` from
/// [`internal_transmittance`]. [`slab_transmittance`] does all these steps for a bare plate. The
/// matching reflected power is [`cascade_reflectance`]. The method is explained in [Coherence
/// (physics)](https://en.wikipedia.org/wiki/Coherence_%28physics%29).
///
/// # References
///
/// - Method: `docs/methods/incoherent.md#cascade_transmittance`.
pub fn cascade_transmittance<T: Float>(
    front_transmittance: T,
    front_reflectance_back: T,
    back_reflectance: T,
    back_transmittance: T,
    internal: T,
) -> Result<T, Error> {
    check_unit("front_transmittance", front_transmittance)?;
    check_unit("front_reflectance_back", front_reflectance_back)?;
    check_unit("back_reflectance", back_reflectance)?;
    check_unit("back_transmittance", back_transmittance)?;
    check_unit("internal", internal)?;
    cascade_transmittance_of(
        front_transmittance,
        front_reflectance_back,
        back_reflectance,
        back_transmittance,
        internal,
    )
}

/// Tells you how much light a thick plate reflects, with no fringes. You need it for a window, a
/// lens or a wafer under broad-band light.
///
/// The reflectance of a bare thick slab, with no interference.
///
/// # Usage
///
/// Compute a bare slab's dimensionless reflected flux fraction with interference averaged out.
/// Use [`crate::film_reflectance`] when coherent film interference must be retained.
/// `ambient` and `exit` are finite positive real indices of lossless surrounding media.
/// `slab.index = n + i k` is dimensionless with finite `n > 0`, `k >= 0`;
/// slab thickness is finite and nonnegative. Vacuum `wavelength` is finite and positive
/// in the same length unit. `angle` is finite in `[0, pi/2)` radians from the normal;
/// choose `S` or `P` polarization. Do not mix length units or use degrees.
/// Zero thickness still uses the incoherent surface cascade, not coherent cancellation.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"ambient"`, `"exit"` or `"wavelength"` when that value is not
/// finite and greater than 0; `"slab"` when the index is not valid or the thickness is not
/// finite and at least 0; `"angle"` when it is not finite or not in `[0, pi/2)`.
/// [`Error::NoValue`] when `1 - Rf' Rb a^2 <= 0`, when an interface carries no energy flux, or
/// when the result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_thinfilm::slab_reflectance;
/// use ricemath_thinfilm::{Complex, Layer, Polarization};
/// // The slab index equals both surrounding media, so the reflectance is 0.
/// let slab = Layer::new(Complex::new(1.5_f64, 0.0), 1_000.0);
/// let r = slab_reflectance(
///     Polarization::S, 1.5, slab, 1.5, 550.0, 0.0,
/// )
/// .unwrap();
/// assert_eq!(r.to_bits(), 0.0_f64.to_bits());
/// ```
///
/// # See also
///
/// - [`slab_transmittance`]: transmitted flux of the slab.
/// - [`cascade_reflectance`]: caller-supplied surface coefficients.
/// - [`film_reflectance`](crate::film_reflectance): coherent interference.
///
/// # How it fits
///
/// Use it instead of [`stack_reflectance`](crate::stack::stack_reflectance) when the layer is so
/// thick that fringes average out. The steps inside are
/// [`interface_reflectance`](crate::interface::interface_reflectance), [`internal_transmittance`]
/// and [`cascade_reflectance`]. The method is explained in
/// [Reflectance](https://en.wikipedia.org/wiki/Reflectance).
///
/// # References
///
/// - Method: `docs/methods/incoherent.md#slab_reflectance`.
pub fn slab_reflectance<T: Float>(
    polarization: Polarization,
    ambient: T,
    slab: Layer<T>,
    exit: T,
    wavelength: T,
    angle: T,
) -> Result<T, Error> {
    check_slab(ambient, slab, exit, wavelength, angle)?;
    let terms = slab_terms(polarization, ambient, slab, exit, wavelength, angle)?;
    cascade_reflectance_of(
        terms.front_reflectance,
        terms.front_transmittance,
        terms.front_reflectance_back,
        terms.front_transmittance_back,
        terms.back_reflectance,
        terms.internal,
    )
}

/// Tells you how much light goes through a thick plate, with no fringes. You need it for a window,
/// a filter glass or a wafer under broad-band light.
///
/// The transmittance of a bare thick slab, with no interference.
///
/// # Usage
///
/// Compute a bare slab's dimensionless transmitted flux fraction with interference averaged out.
/// Use [`crate::film_transmittance`] when coherent film interference must be retained.
/// `ambient` and `exit` are finite positive real indices of lossless surrounding media.
/// `slab.index = n + i k` is dimensionless with finite `n > 0`, `k >= 0`;
/// slab thickness is finite and nonnegative. Vacuum `wavelength` is finite and positive
/// in the same length unit. `angle` is finite in `[0, pi/2)` radians from the normal;
/// choose `S` or `P` polarization. Do not mix length units or use degrees.
/// Zero thickness still uses the incoherent surface cascade, not coherent cancellation.
///
/// # Errors
///
/// [`Error::InvalidInput`] names `ambient`, `exit` or `wavelength` when not finite and
/// positive; `slab` when its index has nonfinite parts, real part <= 0 or imaginary
/// part < 0, or its thickness is nonfinite or negative; `angle` when nonfinite or
/// outside `[0, pi/2)`. [`Error::NoValue`] when an interface has nonpositive incident
/// energy flux, `1 - Rf' Rb a^2 <= 0`, or an intermediate or final result is nonfinite.
///
/// # Examples
///
/// ```
/// use ricemath_thinfilm::slab_transmittance;
/// use ricemath_thinfilm::{Complex, Layer, Polarization};
/// // The slab index equals both surrounding media, so the transmittance is 1.
/// let slab = Layer::new(Complex::new(1.5_f64, 0.0), 1_000.0);
/// let t = slab_transmittance(
///     Polarization::S, 1.5, slab, 1.5, 550.0, 0.0,
/// )
/// .unwrap();
/// assert_eq!(t.to_bits(), 1.0_f64.to_bits());
/// ```
///
/// # See also
///
/// - [`slab_reflectance`]: reflected flux of the slab.
/// - [`cascade_transmittance`]: caller-supplied surface coefficients.
/// - [`film_transmittance`](crate::film_transmittance): coherent interference.
///
/// # How it fits
///
/// Use it instead of [`stack_transmittance`](crate::stack::stack_transmittance) for a layer that is
/// too thick for fringes. The steps inside are
/// [`interface_transmittance`](crate::interface::interface_transmittance),
/// [`internal_transmittance`] and [`cascade_transmittance`]. The method is explained in
/// [Transmittance](https://en.wikipedia.org/wiki/Transmittance).
///
/// # References
///
/// - Method: `docs/methods/incoherent.md#slab_transmittance`.
pub fn slab_transmittance<T: Float>(
    polarization: Polarization,
    ambient: T,
    slab: Layer<T>,
    exit: T,
    wavelength: T,
    angle: T,
) -> Result<T, Error> {
    check_slab(ambient, slab, exit, wavelength, angle)?;
    let terms = slab_terms(polarization, ambient, slab, exit, wavelength, angle)?;
    cascade_transmittance_of(
        terms.front_transmittance,
        terms.front_reflectance_back,
        terms.back_reflectance,
        terms.back_transmittance,
        terms.internal,
    )
}

/// Stack fluxes by the intensity cascade, starting at the exit interface.
fn incoherent_stack_terms<T: Float>(
    polarization: Polarization,
    ambient: T,
    layers: &[Layer<T>],
    exit: T,
    wavelength: T,
    angle: T,
) -> Result<(T, T), Error> {
    check_positive("ambient", ambient)?;
    for &layer in layers {
        check_layer("layers", layer)?;
    }
    check_positive("exit", exit)?;
    check_positive("wavelength", wavelength)?;
    check_angle(angle)?;
    let xi = ambient * angle.sin();
    let n0 = Complex::real(ambient);
    let last = layers.last().map_or(n0, |layer| layer.index);
    let (mut rb, mut tb) = bare_interface(polarization, last, Complex::real(exit), xi)?;
    for (i, layer) in layers.iter().enumerate().rev() {
        let above = i
            .checked_sub(1)
            .and_then(|j| layers.get(j))
            .map_or(n0, |l| l.index);
        let (rf, tf) = bare_interface(polarization, above, layer.index, xi)?;
        let (rfb, tfb) = bare_interface(polarization, layer.index, above, xi)?;
        let a = internal_of(layer.index, layer.thickness, xi, wavelength)?;
        let r = cascade_reflectance_of(rf, tf, rfb, tfb, rb, a)?;
        tb = cascade_transmittance_of(tf, rfb, rb, tb, a)?;
        rb = r;
    }
    Ok((rb, tb))
}

/// Reflectance of any number of bare, thick, incoherent slabs.
/// # Usage
/// Pass positive lossless ambient/exit indices, passive layers with nonnegative thickness,
/// positive wavelength in the thickness unit, and angle in `[0, pi/2)`. Empty layers
/// give a bare interface; zero thickness retains incoherent surfaces. No allocation.
/// # Errors
/// [`Error::InvalidInput`] names the first invalid argument in signature order:
/// `ambient`, `layers`, `exit`, `wavelength`, `angle`, using [`slab_reflectance`] rules.
/// [`Error::NoValue`] indicates nonpositive incident flux, a nonconvergent series,
/// or a nonfinite result. The flux definition is that of the bare slab.
/// # Examples
/// ```
/// use ricemath_thinfilm::{incoherent::incoherent_stack_reflectance, Polarization};
/// let r = incoherent_stack_reflectance(Polarization::S, 1.0_f64, &[], 1.0, 550.0, 0.0)?;
/// assert!(r.abs() < 1e-15);
/// # Ok::<(), ricemath_thinfilm::Error>(())
/// ```
/// # See also
/// [`incoherent_stack_transmittance`], [`incoherent_stack_absorptance`].
///
/// # References
///
/// - Method: `docs/methods/incoherent.md#incoherent_stack_reflectance`.
pub fn incoherent_stack_reflectance<T: Float>(
    polarization: Polarization,
    ambient: T,
    layers: &[Layer<T>],
    exit: T,
    wavelength: T,
    angle: T,
) -> Result<T, Error> {
    incoherent_stack_terms(polarization, ambient, layers, exit, wavelength, angle).map(|rt| rt.0)
}

/// Transmittance includes interface and bulk losses.
/// # Usage
/// Arguments, units and empty-slice behavior follow [`incoherent_stack_reflectance`].
/// # Errors
/// [`Error::InvalidInput`] and [`Error::NoValue`] follow [`incoherent_stack_reflectance`].
/// # Examples
/// Use the arguments in the [`incoherent_stack_reflectance`] example to obtain transmittance.
/// # See also
/// [`incoherent_stack_reflectance`].
///
/// # References
///
/// - Method: `docs/methods/incoherent.md#incoherent_stack_transmittance`.
pub fn incoherent_stack_transmittance<T: Float>(
    polarization: Polarization,
    ambient: T,
    layers: &[Layer<T>],
    exit: T,
    wavelength: T,
    angle: T,
) -> Result<T, Error> {
    incoherent_stack_terms(polarization, ambient, layers, exit, wavelength, angle).map(|rt| rt.1)
}

/// Absorptance is `1 - R - T`; rounding is not clamped.
/// # Usage
/// Arguments, units and empty-slice behavior follow [`incoherent_stack_reflectance`].
/// # Errors
/// [`Error::InvalidInput`] and [`Error::NoValue`] follow [`incoherent_stack_reflectance`].
/// # Examples
/// Use the arguments in the [`incoherent_stack_reflectance`] example to obtain absorptance.
/// # See also
/// [`incoherent_stack_reflectance`].
///
/// # References
///
/// - Method: `docs/methods/incoherent.md#incoherent_stack_absorptance`.
pub fn incoherent_stack_absorptance<T: Float>(
    polarization: Polarization,
    ambient: T,
    layers: &[Layer<T>],
    exit: T,
    wavelength: T,
    angle: T,
) -> Result<T, Error> {
    let (r, t) = incoherent_stack_terms(polarization, ambient, layers, exit, wavelength, angle)?;
    value(T::ONE - r - t)
}

#[rustfmt::skip]
#[path = "generated/incoherent.rs"]
mod forms;
pub use forms::*;
