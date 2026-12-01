//! Colour of a film: the CIE tristimulus values of a reflectance or transmittance spectrum with
//! caller weights, the chromaticity coordinates, and the CIELAB coordinates.
//!
//! Status: planned. Row `FILM-COLOR-TRISTIMULUS-AND-CIELAB` writes this module and its test
//! file `tests/color.rs`, and sets `status: implemented` in `spec/color.yaml`. Nothing else is
//! in this file yet.
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the input
//! rules, the citations and the routes):
//!
//! ```text
//! pub fn tristimulus<T: Float>(spectrum: &[T], x_weights: &[T], y_weights: &[T], z_weights: &[T]) -> Result<[T; 3], Error>
//! pub fn chromaticity<T: Float>(xyz: [T; 3]) -> Result<[T; 2], Error>
//! pub fn cielab<T: Float>(xyz: [T; 3], white: [T; 3]) -> Result<[T; 3], Error>
//! ```
//!
//! Model: the crate holds no colour-matching table and no illuminant table (data of the CIE:
//! the caller gives them). The weights are the products of a colour-matching function, an
//! illuminant and the wavelength step at the sample wavelengths of `spectrum`:
//! `X = 100 sum(s_i x_i) / sum(y_i)` (so a perfect reflector has `Y = 100`), the same for `Y`
//! and `Z`. Chromaticity: `x = X / (X + Y + Z)`, `y = Y / (X + Y + Z)`. CIELAB with the white
//! point `white`: `L* = 116 f(Y/Yn) - 16`, `a* = 500 (f(X/Xn) - f(Y/Yn))`,
//! `b* = 200 (f(Y/Yn) - f(Z/Zn))`, `f(t) = cbrt(t)` for `t > (6/29)^3`, else
//! `t / (3 (6/29)^2) + 4/29`. Results in the order `[X, Y, Z]`, `[x, y]`, `[L*, a*, b*]`.
//!
//! Inputs, checked first in the order of the arguments: `spectrum` not empty with finite
//! values, else `Error::InvalidInput` `"spectrum"`; each weight slice of the same length as
//! `spectrum` with finite values, else its name; `xyz` finite (`chromaticity`) or finite and at
//! least 0 (`cielab`), else `"xyz"`; `white` finite and greater than 0, else `"white"` (write
//! these checks in this module). `Error::NoValue` when `sum(y_i) = 0`, when `X + Y + Z = 0`, or
//! for a result that is not finite.
//!
//! Method (keep the operation order: the tolerance factors of the fixture rows were measured
//! for it, `tools/oracle/mirror.py`). Constants by `T::from_f64`: `D3 = 216/24389`,
//! `KAPPA = 24389/27`, `C1 = 841/108`, `C2 = 4/29`:
//!
//! ```text
//! tristimulus: sx = sy = sz = w = 0; for each i in order: sx = sx + s_i * x_i;
//!              sy = sy + s_i * y_i;  sz = sz + s_i * z_i;  w = w + y_i
//!              k = T::from_f64(100.0) / w;  [sx * k, sy * k, sz * k]
//! chromaticity: sum = (X + Y) + Z;  [X / sum, Y / sum]
//! cielab: tx = X / Xn, ty = Y / Yn, tz = Z / Zn
//!         f(t) = t.cbrt() for t > D3, else t * C1 + C2
//!         diff(t1, t2) = (t1 - t2) * C1 when t1 <= D3 and t2 <= D3, else f(t1) - f(t2)
//!         L* = ty * KAPPA for ty <= D3, else 116 * ty.cbrt() - 16
//!         a* = 500 * diff(tx, ty);  b* = 200 * diff(ty, tz)
//! ```
//!
//! The linear-segment forms of `L*` and `diff` avoid the cancellation of `116 (t C1 + C2) - 16`
//! for a very dark colour (the fixture has `XYZ = 1e-30`).
