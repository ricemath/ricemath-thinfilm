//! Angles of one interface between lossless media: the Brewster angle, the critical angle of
//! total internal reflection, and the angle of refraction (Snell's law).
//!
//! Status: planned. Row `BREWSTER-CRITICAL-AND-REFRACTION-ANGLES` writes this module and its
//! test file `tests/angles.rs`, and sets `status: implemented` in `spec/angles.yaml`. Nothing
//! else is in this file yet.
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the input
//! rules, the citations and the routes):
//!
//! ```text
//! pub fn brewster_angle<T: Float>(incident: T, transmitted: T) -> Result<T, Error>
//! pub fn critical_angle<T: Float>(incident: T, transmitted: T) -> Result<T, Error>
//! pub fn refraction_angle<T: Float>(incident: T, transmitted: T, angle: T) -> Result<T, Error>
//! ```
//!
//! Model: real refractive indices `incident` and `transmitted`; angles in radians from the
//! normal. Brewster: `atan(n2 / n1)`; critical: `asin(n2 / n1)` for `n2 < n1`; refraction:
//! `asin(n1 sin(angle) / n2)`.
//!
//! Inputs, checked first in the order of the arguments: `incident`, `transmitted` finite and
//! greater than 0 (`check_positive`); `angle` finite with `0 <= angle < T::PI * T::HALF`, else
//! `Error::InvalidInput` `"angle"` (write this check in this module). `Error::NoValue` when
//! `transmitted >= incident` (`critical_angle`: no total internal reflection) or when
//! `n1 sin(angle) / n2 > 1` (`refraction_angle`: total internal reflection).
//!
//! Method (keep the operation order: the tolerance factors of the fixture rows were measured
//! for it, `tools/oracle/mirror.py`):
//!
//! ```text
//! brewster:   transmitted.atan2(incident)
//! critical:   transmitted.atan2(((incident - transmitted) * (incident + transmitted)).sqrt())
//! refraction: s = (incident * angle.sin()) / transmitted;  NoValue when s > 1
//!             s.atan2(((T::ONE - s) * (T::ONE + s)).sqrt())
//! ```
//!
//! The `atan2` forms keep the accuracy near `pi/2`, where `asin` of a value near 1 loses it.
