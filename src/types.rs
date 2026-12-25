//! The shared input types of the function modules: the polarization and a layer.
//!
//! Design point C5 (`PLAN.md`). The seed defines them, so that the function rows and the crate
//! root share one definition.

use crate::complex::Complex;

/// The polarization of a plane wave, relative to the plane of incidence.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Polarization {
    /// The electric field normal to the plane of incidence (TE, "senkrecht").
    S,
    /// The electric field in the plane of incidence (TM, "parallel").
    P,
}

/// One homogeneous layer: its complex refractive index `n + i k` and its thickness.
///
/// The thickness and the wavelength of a function call are in the same length unit (any one
/// unit, for example nanometres).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Layer<T> {
    /// The complex refractive index `n + i k` (`n > 0`, `k >= 0`).
    pub index: Complex<T>,
    /// The thickness (at least 0).
    pub thickness: T,
}

impl<T> Layer<T> {
    /// The layer with this index and thickness.
    ///
    /// # Usage
    /// Use the same length unit for thickness and wavelength; optical functions validate inputs.
    /// # Examples
    /// ```
    /// let layer = ricemath_thinfilm::Layer::new(ricemath_thinfilm::Complex::real(1.5_f64), 100.0);
    /// assert!(layer.thickness > 0.0);
    /// ```
    /// # See also
    /// [`crate::film::film_reflectance`], [`Complex::new`].
    ///
    /// # References
    ///
    /// - Method: `docs/methods/types.md#layernew`.
    #[must_use]
    pub const fn new(index: Complex<T>, thickness: T) -> Self {
        Self { index, thickness }
    }
}

#[cfg(test)]
mod tests {
    use super::{Layer, Polarization};
    use crate::complex::Complex;

    #[test]
    fn parts() {
        let l = Layer::new(Complex::new(1.38_f64, 0.0), 99.6);
        assert_eq!(l.thickness.to_bits(), 99.6_f64.to_bits());
        assert_eq!(l, Layer::new(Complex::new(1.38, 0.0), 99.6));
        assert_ne!(Polarization::S, Polarization::P);
        let p = Polarization::P;
        assert_eq!(p, Polarization::P);
    }
}
