//! Ellipsometry: the ellipsometric angles `psi` and `delta` of a pair of reflection
//! coefficients, and the pseudo dielectric function of the two-phase model.
//!
//! Status: planned. Row `ELLIPSOMETRIC-ANGLES-AND-PSEUDO-DIELECTRIC` writes this module and its
//! test file `tests/ellipsometry.rs`, and sets `status: implemented` in `spec/ellipsometry.yaml`.
//! Nothing else is in this file yet.
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the input
//! rules, the citations and the routes):
//!
//! ```text
//! pub fn ellipsometric_angles<T: Float>(r_p: Complex<T>, r_s: Complex<T>) -> Result<[T; 2], Error>
//! pub fn pseudo_dielectric<T: Float>(r_p: Complex<T>, r_s: Complex<T>, ambient: T, angle: T) -> Result<Complex<T>, Error>
//! ```
//!
//! Model: `rho = r_p / r_s = tan(psi) e^(i delta)`; `psi` in `[0, pi/2]`, `delta` in
//! `[-pi, pi]` (the sign of a zero imaginary part chooses `-pi` or `pi`). The coefficients use
//! the `p` convention of `crate::interface` (`r_p = -r_s` at normal incidence). The pseudo
//! dielectric function inverts `rho` of one bare substrate in the ambient medium (real index
//! `ambient`) at the angle of incidence `angle`:
//! `<eps> = ambient^2 sin^2(angle) (1 + tan^2(angle) ((1 - rho) / (1 + rho))^2)`.
//! `ellipsometric_angles` returns `[psi, delta]` in radians.
//!
//! Inputs, checked first in the order of the arguments: `r_p` and `r_s` with finite parts, else
//! `Error::InvalidInput` with the name; `ambient` finite and greater than 0; `angle` finite
//! with `0 < angle < T::PI * T::HALF`, else `"angle"` (write these checks in this module).
//! `Error::NoValue` when `r_p` or `r_s` is 0 (`ellipsometric_angles`), when `r_s` is 0 or
//! `rho = -1` (`pseudo_dielectric`), or for a result that is not finite.
//!
//! Method (keep the operation order: the tolerance factors of the fixture rows were measured
//! for it, `tools/oracle/mirror.py`):
//!
//! ```text
//! angles: mp = r_p.re.hypot(r_p.im);  ms = r_s.re.hypot(r_s.im);  NoValue when mp or ms is 0
//!         psi = mp.atan2(ms)
//!         up = Complex::new(r_p.re / mp, r_p.im / mp);  us = Complex::new(r_s.re / ms, r_s.im / ms)
//!         w = up * us.conj();  delta = w.im.atan2(w.re)
//! pseudo: rho = r_p / r_s;  g = (one - rho) / (one + rho)     (one = Complex::real(T::ONE))
//!         s = angle.sin();  c = angle.cos();  st = s * ambient;  tan = s / c
//!         eps = (one + (g * g).scale(tan * tan)).scale(st * st)
//! ```
//!
//! The textbook `atan(sqrt(re^2 + im^2) / ...)` loses `psi` when the squares underflow: the
//! fixture has `r_p = 1e-25` (`f32`) and `r_p = 1e-160` (`f64`).
