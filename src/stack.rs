//! A coherent multilayer stack: the amplitude coefficients, the reflectance, the transmittance
//! and the absorptance of any number of layers between a lossless ambient medium and a
//! substrate, for `s` and `p` polarization at any angle.
//!
//! Status: planned. Row `COHERENT-MULTILAYER-STACK` writes this module and its test file
//! `tests/stack.rs`, and sets `status: implemented` in `spec/stack.yaml`. Nothing else is in this
//! file yet.
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the input
//! rules, the citations and the routes):
//!
//! ```text
//! pub fn stack_reflection<T: Float>(polarization: Polarization, ambient: T, layers: &[Layer<T>], substrate: Complex<T>, wavelength: T, angle: T) -> Result<Complex<T>, Error>
//! pub fn stack_transmission<T: Float>(polarization: Polarization, ambient: T, layers: &[Layer<T>], substrate: Complex<T>, wavelength: T, angle: T) -> Result<Complex<T>, Error>
//! pub fn stack_reflectance<T: Float>(polarization: Polarization, ambient: T, layers: &[Layer<T>], substrate: Complex<T>, wavelength: T, angle: T) -> Result<T, Error>
//! pub fn stack_transmittance<T: Float>(polarization: Polarization, ambient: T, layers: &[Layer<T>], substrate: Complex<T>, wavelength: T, angle: T) -> Result<T, Error>
//! pub fn stack_absorptance<T: Float>(polarization: Polarization, ambient: T, layers: &[Layer<T>], substrate: Complex<T>, wavelength: T, angle: T) -> Result<T, Error>
//! ```
//!
//! Model: `layers[0]` is next to the ambient medium, the last layer is next to the substrate;
//! an empty slice is the bare interface. Conventions and units as in `crate::film`. The
//! absorptance is the fraction absorbed in the layers, `A = 1 - R - T` (the light that enters
//! an absorbing substrate counts in `T`).
//!
//! Inputs, checked first in the order of the arguments: `ambient` finite and greater than 0;
//! `layers`: each index valid (`check_index`) and each thickness finite and at least 0, else
//! `Error::InvalidInput` `"layers"`; `substrate` valid; `wavelength` finite and greater than
//! 0; `angle` finite with `0 <= angle < T::PI * T::HALF`, else `Error::InvalidInput`
//! `"angle"` (write this check in this module). A result that is not finite gives
//! `Error::NoValue`; the transmittance gives `Error::NoValue` as
//! `crate::interface::power_transmittance` does.
//!
//! Method: the Airy recursion from the substrate up (keep the operation order: the tolerance
//! factors of the fixture rows were measured for it, `tools/oracle/mirror.py`). Use
//! `coefficients`, `q_of` and `power_transmittance` of `crate::interface`. No allocation:
//! iterate the slice from the last layer to the first (`iter().enumerate().rev()`); the medium
//! before layer `j` is `j.checked_sub(1).and_then(|i| layers.get(i))`, or the ambient for `j = 0` (use `get` or iterator
//! pairs, not indexing: the lint `indexing_slicing` is an error):
//!
//! ```text
//! xi = ambient * angle.sin();  n0 = Complex::real(ambient)
//! last = index of the last layer, or n0 for an empty slice
//! (g, tau) = coefficients(polarization, last, substrate, xi)
//! for each layer j from the last to the first, with `before` the medium before it:
//!     beta = q_of(layer.index, xi).scale((T::PI * T::TWO) * (layer.thickness / wavelength))
//!     e1 = beta.cis();  e2 = e1 * e1
//!     (rj, tj) = coefficients(polarization, before, layer.index, xi)
//!     x = g * e2;  den = Complex::real(T::ONE) + rj * x
//!     g = (rj + x) / den;  tau = ((tj * tau) * e1) / den
//! r = g;  t = tau;  R = g.norm_sqr();  T = power_transmittance(polarization, tau, n0, substrate, xi)
//! A = (T::ONE - R) - T
//! ```
//!
//! The recursion is stable for thick absorbing layers (`|e^(i beta)| <= 1`); the textbook
//! transfer matrix overflows for the fixture rows with a gold layer of 3 um (`f32`) and 100 um
//! (`f64`). The absorptance rows have the scale `2 + ...` (fixture header): the bound covers
//! the rounding of `(1 - R) - T`.
