//! Thin-film optics for `f32` and `f64`: the normal index and the Fresnel coefficients of one
//! interface, the Airy formula of one film, coherent multilayer stacks, incoherent thick slabs,
//! ellipsometric angles, the angles of an interface, quarter-wave mirrors and the colour of a
//! film from caller weights.
//!
//! Every optical function works for `s` and `p` polarization ([`Polarization`]) at any angle
//! of incidence, with complex refractive indices `n + i k` of absorbing media ([`Complex`],
//! time factor `exp(-i omega t)`, `k >= 0`). A layer ([`Layer`]) has an index and a thickness;
//! the thickness and the wavelength are in one length unit of the caller. Every function
//! returns a value or an [`Error`]. The functions are generic over the sealed trait [`Float`].
//!
//! This crate is at its start: `PLAN.md` in the repository lists the rows that build it.
//! Today the module [`interface`] is written. Each other function module holds the
//! description of the functions that a row writes; functions are called by their module path,
//! for example `ricemath_thinfilm::interface::interface_reflectance`.
//!
//! The crate is `no_std` without the default feature `std`. It allocates nothing. All
//! transcendental math goes through `libm`, so results are the same bits on every platform.
//!
//! ```
//! use ricemath_thinfilm::{Complex, Polarization, interface_reflectance, interface_transmittance};
//! // Air to glass at 45 degrees: for lossless media R + T = 1.
//! let (air, glass) = (Complex::new(1.0_f64, 0.0), Complex::new(1.5, 0.0));
//! let xi = core::f64::consts::FRAC_PI_4.sin();
//! let r = interface_reflectance(Polarization::S, air, glass, xi).unwrap();
//! let t = interface_transmittance(Polarization::S, air, glass, xi).unwrap();
//! assert!((r + t - 1.0).abs() < 1e-15 && r > 0.09 && r < 0.10);
//! ```
#![cfg_attr(not(feature = "std"), no_std)]
#![forbid(unsafe_code)]

mod complex;
mod error;
mod float;
mod types;

pub mod angles;
pub mod color;
pub mod ellipsometry;
pub mod film;
pub mod incoherent;
pub mod interface;
pub mod quarterwave;
pub mod stack;

pub use complex::Complex;
pub use error::Error;
pub use float::Float;
pub use types::{Layer, Polarization};

// Root-level re-exports of the functions. A function row adds nothing here: the report row of
// release 0.1 adds the re-exports of the functions that the other rows wrote.
pub use interface::{
    fresnel_reflection, fresnel_transmission, interface_reflectance, interface_transmittance,
    normal_index,
};

/// The crate version, from `Cargo.toml`.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

#[cfg(test)]
mod tests {
    #[test]
    fn version_is_set() {
        assert!(super::VERSION.contains('.'));
    }
}
