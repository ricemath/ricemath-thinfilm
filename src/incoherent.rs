//! Incoherent layers: the internal transmittance of a thick layer, the incoherent sum of the
//! multiple reflections between two surfaces, and the reflectance and transmittance of a bare
//! thick slab (no interference, for example a glass plate or a wafer under broad-band light).
//!
//! Status: planned. Row `INCOHERENT-THICK-SLAB` writes this module and its test file
//! `tests/incoherent.rs`, and sets `status: implemented` in `spec/incoherent.yaml`. Nothing
//! else is in this file yet.
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the input
//! rules, the citations and the routes):
//!
//! ```text
//! pub fn internal_transmittance<T: Float>(layer: Layer<T>, tangential_index: T, wavelength: T) -> Result<T, Error>
//! pub fn cascade_reflectance<T: Float>(front_reflectance: T, front_transmittance: T, front_reflectance_back: T, front_transmittance_back: T, back_reflectance: T, internal: T) -> Result<T, Error>
//! pub fn cascade_transmittance<T: Float>(front_transmittance: T, front_reflectance_back: T, back_reflectance: T, back_transmittance: T, internal: T) -> Result<T, Error>
//! pub fn slab_reflectance<T: Float>(polarization: Polarization, ambient: T, slab: Layer<T>, exit: T, wavelength: T, angle: T) -> Result<T, Error>
//! pub fn slab_transmittance<T: Float>(polarization: Polarization, ambient: T, slab: Layer<T>, exit: T, wavelength: T, angle: T) -> Result<T, Error>
//! ```
//!
//! Model: `internal_transmittance` is `|e^(i beta)|^2 = exp(-4 pi d Im(q) / lambda)`, the
//! fraction of the energy flux that crosses the layer once (`q` of `crate::interface`). The
//! cascade sums the intensities of the multiple reflections between a front surface (reflectance
//! `Rf` and transmittance `Tf` from outside, `Rf'` and `Tf'` from inside) and a back surface
//! (`Rb`, `Tb` from inside) with the internal transmittance `a`:
//! `R = Rf + Tf Tf' Rb a^2 / (1 - Rf' Rb a^2)`, `T = Tf Tb a / (1 - Rf' Rb a^2)`. A slab is the
//! cascade of its two bare interfaces (`crate::interface`): from the lossless ambient (real
//! index `ambient`) into the slab, from the slab back to the ambient, and from the slab into the
//! lossless exit medium (real index `exit`).
//!
//! Inputs, checked first in the order of the arguments: `layer`, `slab`: index valid
//! (`check_index`) and thickness finite and at least 0, else `Error::InvalidInput` with the
//! name; `tangential_index` finite and at least 0; `wavelength`, `ambient` and `exit` finite
//! and greater than 0; each argument of a cascade finite and in `[0, 1]`, else
//! `Error::InvalidInput` with its name (write this check in this module); `angle` finite with
//! `0 <= angle < T::PI * T::HALF`, else `"angle"`. `Error::NoValue` when `1 - Rf' Rb a^2 <= 0`
//! (the series does not converge), when an interface has no energy flux
//! (`crate::interface::power_transmittance`), or for a result that is not finite.
//!
//! Method (keep the operation order: the tolerance factors of the fixture rows were measured
//! for it, `tools/oracle/mirror.py`):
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
//!
//! The functions of the cascade may share one crate-internal helper in this module; the
//! public functions check their inputs before they call it.
