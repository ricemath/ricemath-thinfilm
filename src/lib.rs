//! Thin-film optics for `f32` and `f64`: the normal index and the Fresnel coefficients of one
//! interface, the Airy formula of one film, coherent multilayer stacks, incoherent thick slabs,
//! ellipsometric angles, the angles of an interface, quarter-wave mirrors and the colour of a
//! film from caller weights.
//!
//! The `_f32` forms take `f32`. The `_ratio` forms take integers and exact ratios ([`ExactNumber`]).
//!
//! Every optical function works for `s` and `p` polarization ([`Polarization`]) at any angle
//! of incidence, with complex refractive indices `n + i k` of absorbing media ([`Complex`],
//! time factor `exp(-i omega t)`, `k >= 0`). A layer ([`Layer`]) has an index and a thickness;
//! the thickness and the wavelength are in one length unit of the caller. Every function
//! returns a value or an [`Error`]. The functions are generic over the sealed trait [`Float`].
//!
//! Every function listed in the specs is available at the crate root and through their public modules.
//!
//! ```
//! use ricemath_thinfilm as optics;
//! use optics::{Complex, Layer, Polarization};
//! # fn main() -> Result<(), optics::Error> {
//! let glass = Complex::real(1.5_f64);
//! let layer = Layer::new(glass, 100.0);
//! let film = optics::film_reflectance(Polarization::S, 1.0, layer, glass, 550.0, 0.0)?;
//! let stack = optics::stack_reflectance(Polarization::S, 1.0, &[layer], glass, 550.0, 0.0)?;
//! assert!((film - stack).abs() < 1e-15);
//! assert!(optics::internal_transmittance(layer, 0.0, 550.0)? > 0.99);
//! let [psi, _] = optics::ellipsometric_angles(Complex::real(0.2), Complex::real(-0.2))?;
//! assert!(psi > 0.0);
//! assert!(optics::brewster_angle(1.0_f64, 1.5)? > 0.0);
//! let [x, _] = optics::chromaticity([1.0_f64, 1.0, 1.0])?;
//! assert!((x - 1.0 / 3.0).abs() < 1e-15);
//! assert!(optics::quarter_wave_thickness(1.5_f64, 550.0, 0.0)? > 0.0);
//! # Ok(())
//! # }
//! ```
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
#![cfg_attr(not(feature = "simd"), forbid(unsafe_code))]
#![cfg_attr(feature = "simd", deny(unsafe_code))]

mod complex;
mod error;
mod float;
mod number;
#[cfg(all(feature = "simd", feature = "std"))]
mod simd;
mod types;

pub mod angles;
pub mod batch;
pub mod color;
pub mod ellipsometry;
pub mod film;
pub mod incoherent;
pub mod interface;
pub mod quarterwave;
pub mod stack;
pub mod uncertain;

pub use complex::Complex;
pub use error::Error;
pub use float::Float;
pub use number::{ExactNumber, Fraction};
pub use types::{Layer, Polarization};

pub use angles::{
    brewster_angle, brewster_angle_ratio, critical_angle, critical_angle_ratio,
    penetration_depth_ratio, refraction_angle, refraction_angle_ratio, tir_phase_difference_ratio,
    tir_phase_shifts_ratio,
};
pub use batch::{
    BatchError, batch_kernel, chromaticity_batch, delta_e76_batch, ideal_ar_index_batch,
};
pub use color::{chromaticity, cielab, tristimulus, tristimulus_ratio};
pub use ellipsometry::{
    ellipsometric_angles, ellipsometric_nsc_ratio, pseudo_dielectric,
    pseudo_dielectric_from_angles_ratio, pseudo_dielectric_ratio, rho_from_angles_ratio,
    stack_ellipsometric_angles_ratio,
};
pub use film::{
    film_extremum_wavelength_ratio, film_phase_thickness_ratio, film_reflectance,
    film_reflectance_ratio, film_reflection, film_reflection_ratio,
    film_thickness_from_fringes_ratio, film_transmission, film_transmission_ratio,
    film_transmittance, film_transmittance_ratio,
};
pub use incoherent::{
    cascade_reflectance, cascade_reflectance_ratio, cascade_transmittance,
    cascade_transmittance_ratio, internal_transmittance, slab_reflectance, slab_transmittance,
};
pub use quarterwave::{
    bragg_bandwidth, bragg_bandwidth_ratio, bragg_reflectance, bragg_reflectance_ratio,
    ideal_ar_index_ratio, quarter_wave_ar_reflectance_ratio, quarter_wave_thickness,
    quarter_wave_thickness_ratio, v_coat_thicknesses_ratio,
};
pub use stack::{
    stack_absorptance, stack_absorptance_ratio, stack_absorption_density_ratio,
    stack_flux_at_ratio, stack_layer_absorptance_ratio, stack_reflectance, stack_reflectance_ratio,
    stack_reflection, stack_reflection_ratio, stack_transmission, stack_transmission_ratio,
    stack_transmittance, stack_transmittance_ratio,
};

pub use interface::{
    debye_waller_reflection_ratio, fresnel_reflection, fresnel_reflection_ratio,
    fresnel_transmission, fresnel_transmission_ratio, interface_reflectance,
    interface_reflectance_ratio, interface_transmittance, interface_transmittance_ratio,
    normal_index, normal_index_ratio, rough_interface_reflectance_ratio, rough_reflection_ratio,
    rough_transmission_ratio,
};

/// The crate version, from `Cargo.toml`.
///
/// ```
/// assert!(!ricemath_thinfilm::VERSION.is_empty());
/// ```
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

#[cfg(test)]
mod tests {
    #[test]
    fn version_is_set() -> Result<(), &'static str> {
        assert_eq!(super::VERSION, "0.1.2");
        assert!(
            include_str!("../Cargo.lock")
                .contains("name = \"ricemath-thinfilm\"\nversion = \"0.1.2\"")
        );
        assert!(include_str!("../CITATION.cff").contains("\nversion: 0.1.2\n"));
        let readme = include_str!("../README.md");
        let report = include_str!("../docs/validation-report.json");
        // Each accuracy item is "- `name`: ...; `f64` error / limit: a / b; `f32` ...".
        let rows = || {
            readme
                .lines()
                .filter(|line| line.starts_with("- `") && line.contains("`f64` error / limit: "))
        };
        assert_eq!(rows().count(), 30);
        // Given the report, each README row must retain both measured errors and bounds.
        for line in report.lines().filter(|line| line.starts_with("  \"")) {
            let (name, values) = line
                .trim()
                .trim_start_matches('"')
                .split_once('"')
                .ok_or("missing function name")?;
            let row = rows()
                .find(|row| {
                    row.strip_prefix("- `")
                        .and_then(|rest| rest.strip_prefix(name))
                        .is_some_and(|rest| rest.starts_with("`: returns "))
                })
                .ok_or("missing README function")?;
            for kind in ["f64", "f32"] {
                let data = values.split_once(kind).ok_or("missing float type")?.1;
                let bound = data
                    .split_once("\"k\": ")
                    .ok_or("missing bound")?
                    .1
                    .split(',')
                    .next()
                    .ok_or("empty bound")?;
                let error = data
                    .split_once("\"largest_o_error\": ")
                    .ok_or("missing error")?
                    .1
                    .split(',')
                    .next()
                    .ok_or("empty error")?;
                let cell = row
                    .split('`')
                    .skip_while(|part| *part != kind)
                    .nth(1)
                    .and_then(|part| part.strip_prefix(" error / limit: "))
                    .ok_or("missing error cell")?;
                let cell = cell.split(';').next().ok_or("empty error cell")?;
                let cell = cell.trim_end_matches('.');
                assert_eq!(cell.trim().split_once(" / "), Some((error, bound)));
            }
        }
        let checklist = include_str!("../docs/release-checklist-0.1.md");
        for required in [
            "licence",
            "cargo package --list --allow-dirty --offline",
            "publish = false",
            "cargo publish --dry-run --locked",
            "git tag -a v0.1.0",
            "git push origin",
            "O1:",
            "O2:",
            "O3:",
            "All 3 fixture files are included; missing fixture files: 0.",
        ] {
            assert!(
                checklist.contains(required),
                "missing checklist item: {required}"
            );
        }
        Ok(())
    }
}

mod numeric_slope;
