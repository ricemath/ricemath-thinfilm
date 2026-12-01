//! Quarter-wave design: the quarter-wave thickness of a layer, the reflectance of a quarter-wave
//! mirror (Bragg mirror) at its design wavelength, and the width of its high-reflectance band.
//!
//! Status: planned. Row `QUARTER-WAVE-AND-BRAGG-MIRROR` writes this module and its test file
//! `tests/quarterwave.rs`, and sets `status: implemented` in `spec/quarterwave.yaml`. Nothing
//! else is in this file yet.
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the input
//! rules, the citations and the routes):
//!
//! ```text
//! pub fn quarter_wave_thickness<T: Float>(index: T, wavelength: T, tangential_index: T) -> Result<T, Error>
//! pub fn bragg_reflectance<T: Float>(high: T, low: T, pairs: u32, ambient: T, substrate: T) -> Result<T, Error>
//! pub fn bragg_bandwidth<T: Float>(high: T, low: T) -> Result<T, Error>
//! ```
//!
//! Model: lossless media, real indices. Quarter-wave thickness at the tangential index `xi`:
//! `d = lambda / (4 sqrt(n^2 - xi^2))`. Bragg mirror `(H L)^pairs` between the ambient and the
//! substrate, the `high` layer next to the ambient, at normal incidence and at the design
//! wavelength: `Y = (high / low)^(2 pairs) substrate`, `R = ((ambient - Y) / (ambient + Y))^2`.
//! Band width (full width in `g = lambda0 / lambda`):
//! `(4 / pi) asin(|high - low| / (high + low))`.
//!
//! Inputs, checked first in the order of the arguments: `index`, `wavelength`, `high`, `low`,
//! `ambient`, `substrate` finite and greater than 0 (`check_positive`); `tangential_index`
//! finite and at least 0. `Error::NoValue` when `tangential_index >= index` (no propagating
//! wave) or for a result that is not finite.
//!
//! Method (keep the operation order: the tolerance factors of the fixture rows were measured
//! for it, `tools/oracle/mirror.py`):
//!
//! ```text
//! quarter:   c = ((index - xi) * (index + xi)).sqrt();  wavelength / (c * (T::TWO * T::TWO))
//! bragg:     g = T::from_f64(f64::from(pairs)) * (high / low).ln() + T::HALF * (substrate / ambient).ln()
//!            r = g.tanh();  r * r
//! bandwidth: T::from_f64(4 / pi) * (high - low).abs().atan2(T::TWO * (high.sqrt() * low.sqrt()))
//! ```
//!
//! `(ambient - Y) / (ambient + Y) = -tanh(ln(Y / ambient) / 2)`: the textbook power `Y`
//! overflows for 2000 pairs (`f64`) and 100 pairs (`f32`). The `atan2` form of the band width
//! keeps the accuracy where `|high - low| / (high + low)` is near 1 (fixture row `1e3, 1e-3`),
//! where the textbook `asin` loses it.
