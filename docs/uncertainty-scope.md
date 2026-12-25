# Numbers with uncertainty: scope

**Languages:** [Rust](https://github.com/ricemath/ricemath-thinfilm/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-thinfilm/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-thinfilm/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-thinfilm/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-thinfilm/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-thinfilm/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-thinfilm/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-thinfilm/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/pages/under-construction.md#vb) | [COBOL](https://github.com/ricemath/ricemath-thinfilm/blob/main/cobol/README.md)

A plain call continues to return the same result. This page records the proposed scope
for numbers with uncertainty; it does not add that API. Inputs and results use the caller's
length unit, dimensionless indices and radians. Array inputs remain outside this scope,
including fixed-size color triples. Small records returned from scalar inputs are in scope.
An integer parameter such as an interference order or pair count stays exact.

## Release notes

The current plain API is pinned for both floating-point types. The scope includes scalar
optical calculations and excludes arrays, batch calls and numeric helpers.

Java has a same-name `Measured` overload for each in-scope method; plain calls do not change.

The Excel add-in and the XLL have a function with the suffix `_U` for each in-scope method (38 functions). The same name cannot work, because a cell holds one number. Plain formulas do not change.
Python and R: each in-scope function accepts uncertain numbers under its plain name; plain calls do not change. The user pages are `python/README.md`, `docs/python.md` and `r/README.md`.

Go: each in-scope function has a `U` form (`Measured` inputs, a `Result` with value, standard deviation and gradient) and a `Propagate` form (slices and a correlation matrix). Plain calls do not change. The user page is `docs/go.md`. `tests/go_uncertain_coverage.rs` runs in the gate and fails when one form is removed. These functions have no Go form, each for the reason given:

- `normal_index`: Takes or returns a complex measured number; the Go uncertain API has only real Measured[T] and a Result with one real value, and the dual type is real.
- `fresnel_reflection`: Takes or returns a complex measured number; the Go uncertain API has only real Measured[T] and a Result with one real value, and the dual type is real.
- `fresnel_transmission`: Takes or returns a complex measured number; the Go uncertain API has only real Measured[T] and a Result with one real value, and the dual type is real.
- `interface_reflectance`: Takes or returns a complex measured number; the Go uncertain API has only real Measured[T] and a Result with one real value, and the dual type is real.
- `interface_transmittance`: Takes or returns a complex measured number; the Go uncertain API has only real Measured[T] and a Result with one real value, and the dual type is real.
- `rough_reflection`: Takes or returns a complex measured number; the Go uncertain API has only real Measured[T] and a Result with one real value, and the dual type is real.
- `rough_transmission`: Takes or returns a complex measured number; the Go uncertain API has only real Measured[T] and a Result with one real value, and the dual type is real.
- `rough_interface_reflectance`: Takes or returns a complex measured number; the Go uncertain API has only real Measured[T] and a Result with one real value, and the dual type is real.
- `debye_waller_reflection`: Takes or returns a complex measured number; the Go uncertain API has only real Measured[T] and a Result with one real value, and the dual type is real.
- `rho_from_angles`: Takes or returns a complex measured number; the Go uncertain API has only real Measured[T] and a Result with one real value, and the dual type is real.
- `pseudo_dielectric`: Takes or returns a complex measured number; the Go uncertain API has only real Measured[T] and a Result with one real value, and the dual type is real.
- `pseudo_dielectric_from_angles`: Takes or returns a complex measured number; the Go uncertain API has only real Measured[T] and a Result with one real value, and the dual type is real.
- `film_reflection`: Takes a complex-index measured layer; the Go Measured[T] and dual type are real only.
- `film_transmission`: Takes a complex-index measured layer; the Go Measured[T] and dual type are real only.
- `film_reflectance`: Takes a complex-index measured layer; the Go Measured[T] and dual type are real only.
- `film_transmittance`: Takes a complex-index measured layer; the Go Measured[T] and dual type are real only.
- `film_phase_thickness`: Takes a complex-index measured layer; the Go Measured[T] and dual type are real only.
- `slab_reflectance`: Takes a complex-index measured layer; the Go Measured[T] and dual type are real only.
- `slab_transmittance`: Takes a complex-index measured layer; the Go Measured[T] and dual type are real only.
- `ellipsometric_angles`: Returns several outputs; the Go Result type holds one real value and one gradient.
- `ellipsometric_nsc`: Returns several outputs; the Go Result type holds one real value and one gradient.
- `v_coat_thicknesses`: Returns several outputs; the Go Result type holds one real value and one gradient.

## What each calculation gives you

### brewster_angle

**In plain words:** **In plain words:** Tells you at which angle the light of one polarization (P) does not reflect at all from a boundary. You need it to design a glass surface or a filter that passes one polarization.

### critical_angle

**In plain words:** **In plain words:** Tells you at which angle the light stays fully inside a dense material and does not come out. You need it for prisms, fibres and light guides.

### refraction_angle

**In plain words:** **In plain words:** Tells you in which direction the light goes after it crosses a boundary. You need it to follow a ray through glass or water.

### tristimulus

**In plain words:** **In plain words:** Tells you the three colour values (X, Y and Z) of a film from its spectrum. You need it to know what colour a coating has to the eye.

### chromaticity

**In plain words:** **In plain words:** Tells you the colour of a light apart from its brightness. You need it to place a colour on a colour chart.

### cielab

**In plain words:** **In plain words:** Tells you a colour in the CIELAB system, where the distance between two colours is close to what the eye sees. You need it to say how much two coatings differ in colour.

### chromaticity_batch

**In plain words:** **In plain words:** Does `chromaticity` for a list of colours in one call. You need it to place many colours on a chart.

### delta_e76_batch

**In plain words:** **In plain words:** Does `delta_e76` for lists of colour pairs in one call. You need it to compare many colours with a target.

### ideal_ar_index_batch

**In plain words:** **In plain words:** Does `ideal_ar_index` for lists of media in one call. You need it to size coatings for many glasses.

### batch_kernel

**In plain words:** **In plain words:** Tells you which kernel the batch functions use. You need it to know if a faster kernel is on.

### ellipsometric_angles

**In plain words:** **In plain words:** Tells you the two ellipsometer angles, psi and delta, from the reflection of the two polarizations. You need it to compare a calculation with an ellipsometer measurement.

### pseudo_dielectric

**In plain words:** **In plain words:** Tells you the one material property that would give the measured reflection if the sample was one bare, flat material. You need it for a quick check of a measurement.

### film_reflection

**In plain words:** **In plain words:** Tells you the size and phase of the reflected light wave from one film on a substrate. You need it when you combine the phase with other results.

### film_transmission

**In plain words:** **In plain words:** Tells you the size and phase of the light wave that goes through one film into the substrate. You need it when you combine the phase with other results.

### film_reflectance

**In plain words:** **In plain words:** Tells you how much of the light one film reflects. You need it to design a mirror or an anti-reflection coating.

### film_transmittance

**In plain words:** **In plain words:** Tells you how much of the light goes through one film into the substrate. You need it to design a filter or a window coating.

### stack_reflection

**In plain words:** **In plain words:** Tells you the size and phase of the reflected light wave from a stack of layers. You need it to combine the phase with other results.

### stack_transmission

**In plain words:** **In plain words:** Tells you the size and phase of the light wave that goes through a stack of layers. You need it to combine the phase with other results.

### stack_reflectance

**In plain words:** **In plain words:** Tells you how much of the light a stack of layers reflects. You need it to design mirrors, filters and anti-reflection coatings.

### stack_transmittance

**In plain words:** **In plain words:** Tells you how much of the light goes through a stack of layers. You need it to design filters and windows.

### stack_absorptance

**In plain words:** **In plain words:** Tells you how much of the light the layers absorb. You need it to find the heat in a coating or the loss in a mirror.

### normal_index

**In plain words:** **In plain words:** Tells you how fast a light wave moves toward a boundary in a material, at a given angle. You need it as a step to other boundary results.

### fresnel_reflection

**In plain words:** **In plain words:** Tells you the size and phase of the reflected wave at one boundary. You need it when you build a stack by hand.

### fresnel_transmission

**In plain words:** **In plain words:** Tells you the size and phase of the wave that crosses one boundary. You need it when you build a stack by hand.

### interface_reflectance

**In plain words:** **In plain words:** Tells you how much of the light one boundary reflects. You need it to find the loss at a glass surface.

### interface_transmittance

**In plain words:** **In plain words:** Tells you how much of the light goes through one boundary. You need it to find how much light a surface lets in.

### internal_transmittance

**In plain words:** **In plain words:** Tells you what share of the light power crosses a layer once, with no boundary loss. You need it to find how much a thick absorbing plate dims the light.

### cascade_reflectance

**In plain words:** **In plain words:** Tells you the total reflection of a thick layer when you know the values of its two surfaces. You need it when you work with surface values that you measured.

### cascade_transmittance

**In plain words:** **In plain words:** Tells you the total light that goes through a thick layer when you know the values of its two surfaces. You need it when you work with surface values that you measured.

### slab_reflectance

**In plain words:** **In plain words:** Tells you how much light a thick plate reflects, with no fringes. You need it for a window, a lens or a wafer under broad-band light.

### slab_transmittance

**In plain words:** **In plain words:** Tells you how much light goes through a thick plate, with no fringes. You need it for a window, a filter glass or a wafer under broad-band light.

### quarter_wave_thickness

**In plain words:** **In plain words:** Tells you how thick a layer must be for a quarter-wave coating at your wavelength. You need it when you start a coating design.

### bragg_reflectance

**In plain words:** **In plain words:** Tells you how much light a quarter-wave mirror reflects at its design wavelength. You need it to decide how many layer pairs a mirror needs.

### bragg_bandwidth

**In plain words:** **In plain words:** Tells you how wide the band of high reflection of a quarter-wave mirror is. You need it to choose the two materials for a mirror of a given width.

## Technical notes

Generated by `python3 -I tools/oracle/gen_uncertainty_scope.py`; do not edit by hand.
Local sources only: the declarations and checks in `src/`, including the shared checks
in `src/error.rs`. No outside text was read. Run the generator with mpmath installed.
All accepted numeric inputs must be finite; every optical result must be finite, otherwise
`NoValue` is returned. Overflow, underflow, signed zero and rounding are floating-point
limits rather than additional physical regimes. f32 has the same mathematical domain as
f64, but a smaller representable range. A zero denominator or a nonfinite result is an error,
not a numeric jump to be propagated as a finite uncertainty.

## Complete public function inventory

The path disambiguates methods with the same name. Re-exports denote the same function.
The sealed Float methods are listed for completeness; private implementation methods are excluded.

| Public function | Decision | Input limits | Seam notes |
|---|---|---|---|
| `src/angles.rs::brewster_angle` | In scope | positive finite incident, transmitted | S0 |
| `src/angles.rs::critical_angle` | In scope | positive indices; transmitted < incident | S1 |
| `src/angles.rs::refraction_angle` | In scope | positive indices; 0 <= angle < pi/2; incident sin(angle) <= transmitted | S2 |
| `src/angles.rs::tir_phase_shifts` | In scope | positive indices; transmitted < incident; critical < angle < pi/2 | S3 |
| `src/angles.rs::tir_phase_difference` | In scope | same as tir_phase_shifts | S3 |
| `src/angles.rs::penetration_depth` | In scope | TIR domain as S3; positive finite wavelength | S3 |
| `src/batch/kernel.rs::batch_kernel` | Not in scope: kernel selection helper | — | — |
| `src/batch/kernel.rs::force_scalar_kernel` | Not in scope: kernel selection helper | — | — |
| `src/batch.rs::chromaticity_batch` | Not in scope: arrays, slices, batch or output buffer | — | — |
| `src/batch.rs::delta_e76_batch` | Not in scope: arrays, slices, batch or output buffer | — | — |
| `src/batch.rs::ideal_ar_index_batch` | Not in scope: arrays, slices, batch or output buffer | — | — |
| `src/color.rs::tristimulus` | Not in scope: arrays, slices, batch or output buffer | — | — |
| `src/color.rs::chromaticity` | Not in scope: takes arrays | — | — |
| `src/color.rs::cielab` | Not in scope: takes arrays | — | — |
| `src/color.rs::xyz_from_cielab` | Not in scope: takes arrays | — | — |
| `src/color.rs::cielch` | Not in scope: takes arrays | — | — |
| `src/color.rs::delta_e76` | Not in scope: takes arrays | — | — |
| `src/color.rs::delta_e2000` | Not in scope: takes arrays | — | — |
| `src/complex.rs::new` | Not in scope: numeric helper or constructor | — | — |
| `src/complex.rs::real` | Not in scope: numeric helper or constructor | — | — |
| `src/complex.rs::conj` | Not in scope: numeric helper or constructor | — | — |
| `src/complex.rs::norm_sqr` | Not in scope: numeric helper or constructor | — | — |
| `src/complex.rs::abs` | Not in scope: numeric helper or constructor | — | — |
| `src/complex.rs::scale` | Not in scope: numeric helper or constructor | — | — |
| `src/complex.rs::sqrt` | Not in scope: numeric helper or constructor | — | — |
| `src/complex.rs::cis` | Not in scope: numeric helper or constructor | — | — |
| `src/complex.rs::is_finite` | Not in scope: numeric helper or constructor | — | — |
| `src/ellipsometry.rs::ellipsometric_angles` | In scope | finite nonzero complex r_p and r_s | S7 |
| `src/ellipsometry.rs::pseudo_dielectric` | In scope | finite coefficients; r_s != 0; r_p/r_s != -1; ambient > 0; 0 < angle < pi/2 | S8 |
| `src/ellipsometry.rs::stack_ellipsometric_angles` | Not in scope: arrays, slices, batch or output buffer | — | — |
| `src/ellipsometry.rs::rho_from_angles` | In scope | finite 0 <= psi < pi/2; finite delta | S0 |
| `src/ellipsometry.rs::ellipsometric_nsc` | In scope | finite 0 <= psi < pi/2; finite delta | S0 |
| `src/ellipsometry.rs::pseudo_dielectric_from_angles` | In scope | rho_from_angles domain; ambient > 0; 0 < angle < pi/2; rho != -1 | S8 |
| `src/film.rs::film_reflection` | In scope | ambient > 0; film n > 0, k >= 0, thickness >= 0; substrate n > 0, k >= 0; wavelength > 0; 0 <= angle < pi/2; nonzero Airy denominator | S5 |
| `src/film.rs::film_transmission` | In scope | ambient > 0; film n > 0, k >= 0, thickness >= 0; substrate n > 0, k >= 0; wavelength > 0; 0 <= angle < pi/2; nonzero Airy denominator | S5 |
| `src/film.rs::film_reflectance` | In scope | ambient > 0; film n > 0, k >= 0, thickness >= 0; substrate n > 0, k >= 0; wavelength > 0; 0 <= angle < pi/2; nonzero Airy denominator | S5 |
| `src/film.rs::film_transmittance` | In scope | ambient > 0; film n > 0, k >= 0, thickness >= 0; substrate n > 0, k >= 0; wavelength > 0; 0 <= angle < pi/2; nonzero Airy denominator | S5 |
| `src/film.rs::film_phase_thickness` | In scope | ambient > 0; film n > 0, k >= 0, thickness >= 0; wavelength > 0; 0 <= angle < pi/2 | S4 |
| `src/film.rs::film_extremum_wavelength` | In scope | ambient, film_index, thickness > 0; 0 <= angle < pi/2; q > 0; exact whole order >= 1 | S9 |
| `src/film.rs::film_thickness_from_fringes` | In scope | ambient, film_index, wavelengths > 0; wavelengths unequal; 0 <= angle < pi/2; q > 0 | S9 |
| `src/float.rs::Float::from_f64` | Not in scope: sealed numeric helper | — | — |
| `src/float.rs::Float::to_f64` | Not in scope: sealed numeric helper | — | — |
| `src/float.rs::Float::abs` | Not in scope: sealed numeric helper | — | — |
| `src/float.rs::Float::min` | Not in scope: sealed numeric helper | — | — |
| `src/float.rs::Float::max` | Not in scope: sealed numeric helper | — | — |
| `src/float.rs::Float::sqrt` | Not in scope: sealed numeric helper | — | — |
| `src/float.rs::Float::cbrt` | Not in scope: sealed numeric helper | — | — |
| `src/float.rs::Float::exp` | Not in scope: sealed numeric helper | — | — |
| `src/float.rs::Float::ln` | Not in scope: sealed numeric helper | — | — |
| `src/float.rs::Float::sin` | Not in scope: sealed numeric helper | — | — |
| `src/float.rs::Float::cos` | Not in scope: sealed numeric helper | — | — |
| `src/float.rs::Float::tanh` | Not in scope: sealed numeric helper | — | — |
| `src/float.rs::Float::asin` | Not in scope: sealed numeric helper | — | — |
| `src/float.rs::Float::atan2` | Not in scope: sealed numeric helper | — | — |
| `src/float.rs::Float::hypot` | Not in scope: sealed numeric helper | — | — |
| `src/float.rs::Float::is_nan` | Not in scope: sealed numeric helper | — | — |
| `src/float.rs::Float::is_finite` | Not in scope: sealed numeric helper | — | — |
| `src/float.rs::Float::is_sign_negative` | Not in scope: sealed numeric helper | — | — |
| `src/incoherent.rs::internal_transmittance` | In scope | layer n > 0, k >= 0, thickness >= 0; xi >= 0; wavelength > 0 | S4 |
| `src/incoherent.rs::cascade_reflectance` | In scope | all inputs finite in [0,1]; 1 - front_reflectance_back back_reflectance internal^2 > 0 | S10 |
| `src/incoherent.rs::cascade_transmittance` | In scope | all inputs finite in [0,1]; same positive denominator as cascade_reflectance | S10 |
| `src/incoherent.rs::slab_reflectance` | In scope | ambient, exit > 0; slab n > 0, k >= 0, thickness >= 0; wavelength > 0; 0 <= angle < pi/2; positive incident flux and cascade denominator | S5, S10 |
| `src/incoherent.rs::slab_transmittance` | In scope | ambient, exit > 0; slab n > 0, k >= 0, thickness >= 0; wavelength > 0; 0 <= angle < pi/2; positive incident flux and cascade denominator | S5, S10 |
| `src/incoherent.rs::incoherent_stack_reflectance` | Not in scope: arrays, slices, batch or output buffer | — | — |
| `src/incoherent.rs::incoherent_stack_transmittance` | Not in scope: arrays, slices, batch or output buffer | — | — |
| `src/incoherent.rs::incoherent_stack_absorptance` | Not in scope: arrays, slices, batch or output buffer | — | — |
| `src/interface.rs::normal_index` | In scope | index n > 0, k >= 0; tangential_index >= 0; all finite | S4 |
| `src/interface.rs::fresnel_reflection` | In scope | incident/transmitted n > 0, k >= 0; xi >= 0; finite; nonzero Fresnel denominator; transmittance requires incident flux > 0 | S5 |
| `src/interface.rs::fresnel_transmission` | In scope | incident/transmitted n > 0, k >= 0; xi >= 0; finite; nonzero Fresnel denominator; transmittance requires incident flux > 0 | S5 |
| `src/interface.rs::interface_reflectance` | In scope | incident/transmitted n > 0, k >= 0; xi >= 0; finite; nonzero Fresnel denominator; transmittance requires incident flux > 0 | S5 |
| `src/interface.rs::interface_transmittance` | In scope | incident/transmitted n > 0, k >= 0; xi >= 0; finite; nonzero Fresnel denominator; transmittance requires incident flux > 0 | S5 |
| `src/interface.rs::rough_reflection` | In scope | Fresnel domain S5; wavelength > 0; roughness >= 0; all finite | S6 |
| `src/interface.rs::debye_waller_reflection` | In scope | Fresnel domain S5; wavelength > 0; roughness >= 0; all finite | S6 |
| `src/interface.rs::rough_transmission` | In scope | Fresnel domain S5; wavelength > 0; roughness >= 0; all finite | S6 |
| `src/interface.rs::rough_interface_reflectance` | In scope | Fresnel domain S5; wavelength > 0; roughness >= 0; all finite | S6 |
| `src/quarterwave.rs::quarter_wave_thickness` | In scope | index, wavelength > 0; 0 <= tangential_index < index | S9 |
| `src/quarterwave.rs::bragg_reflectance` | In scope | high, low, ambient, substrate > 0; pairs exact u32 | S11 |
| `src/quarterwave.rs::ideal_ar_index` | In scope | ambient, substrate > 0; all finite | S0 |
| `src/quarterwave.rs::quarter_wave_ar_reflectance` | In scope | ambient, film, substrate > 0; all finite | S0 |
| `src/quarterwave.rs::v_coat_thicknesses` | In scope | all inputs finite positive; equal indices or bc > 0, ae >= 0, a != 0 (S13) | S13 |
| `src/quarterwave.rs::bragg_bandwidth` | In scope | high, low finite positive | S12 |
| `src/stack.rs::stack_reflection` | Not in scope: arrays, slices, batch or output buffer | — | — |
| `src/stack.rs::stack_transmission` | Not in scope: arrays, slices, batch or output buffer | — | — |
| `src/stack.rs::stack_reflectance` | Not in scope: arrays, slices, batch or output buffer | — | — |
| `src/stack.rs::stack_transmittance` | Not in scope: arrays, slices, batch or output buffer | — | — |
| `src/stack.rs::stack_absorptance` | Not in scope: arrays, slices, batch or output buffer | — | — |
| `src/stack.rs::stack_layer_absorptance` | Not in scope: arrays, slices, batch or output buffer | — | — |
| `src/stack.rs::stack_layer_absorptances` | Not in scope: arrays, slices, batch or output buffer | — | — |
| `src/stack.rs::stack_flux_at` | Not in scope: arrays, slices, batch or output buffer | — | — |
| `src/stack.rs::stack_absorption_density` | Not in scope: arrays, slices, batch or output buffer | — | — |
| `src/types.rs::new` | Not in scope: numeric helper or constructor | — | — |
| `src/uncertain/angles.rs::brewster_angle_u` | Not in scope: uncertainty API (already propagates uncertainty) | — | — |
| `src/uncertain/angles.rs::brewster_angle_propagate` | Not in scope: uncertainty API (already propagates uncertainty) | — | — |
| `src/uncertain/angles.rs::critical_angle_u` | Not in scope: uncertainty API (already propagates uncertainty) | — | — |
| `src/uncertain/angles.rs::critical_angle_propagate` | Not in scope: uncertainty API (already propagates uncertainty) | — | — |
| `src/uncertain/angles.rs::refraction_angle_u` | Not in scope: uncertainty API (already propagates uncertainty) | — | — |
| `src/uncertain/angles.rs::refraction_angle_propagate` | Not in scope: uncertainty API (already propagates uncertainty) | — | — |
| `src/uncertain/angles.rs::tir_phase_difference_u` | Not in scope: uncertainty API (already propagates uncertainty) | — | — |
| `src/uncertain/angles.rs::tir_phase_difference_propagate` | Not in scope: uncertainty API (already propagates uncertainty) | — | — |
| `src/uncertain/angles.rs::penetration_depth_u` | Not in scope: uncertainty API (already propagates uncertainty) | — | — |
| `src/uncertain/angles.rs::penetration_depth_propagate` | Not in scope: uncertainty API (already propagates uncertainty) | — | — |
| `src/uncertain/angles.rs::tir_phase_shifts_u` | Not in scope: uncertainty API (already propagates uncertainty) | — | — |
| `src/uncertain/angles.rs::tir_phase_shifts_propagate` | Not in scope: uncertainty API (already propagates uncertainty) | — | — |
| `src/uncertain/film.rs::new_u` | Not in scope: uncertainty API (already propagates uncertainty) | — | — |
| `src/uncertain/film.rs::film_phase_thickness_u` | Not in scope: uncertainty API (already propagates uncertainty) | — | — |
| `src/uncertain/film.rs::film_phase_thickness_propagate` | Not in scope: uncertainty API (already propagates uncertainty) | — | — |
| `src/uncertain/film.rs::film_extremum_wavelength_u` | Not in scope: uncertainty API (already propagates uncertainty) | — | — |
| `src/uncertain/film.rs::film_extremum_wavelength_propagate` | Not in scope: uncertainty API (already propagates uncertainty) | — | — |
| `src/uncertain/film.rs::film_thickness_from_fringes_u` | Not in scope: uncertainty API (already propagates uncertainty) | — | — |
| `src/uncertain/film.rs::film_thickness_from_fringes_propagate` | Not in scope: uncertainty API (already propagates uncertainty) | — | — |
| `src/uncertain/film.rs::internal_transmittance_u` | Not in scope: uncertainty API (already propagates uncertainty) | — | — |
| `src/uncertain/film.rs::internal_transmittance_propagate` | Not in scope: uncertainty API (already propagates uncertainty) | — | — |
| `src/uncertain/film.rs::cascade_reflectance_u` | Not in scope: uncertainty API (already propagates uncertainty) | — | — |
| `src/uncertain/film.rs::cascade_reflectance_propagate` | Not in scope: uncertainty API (already propagates uncertainty) | — | — |
| `src/uncertain/film.rs::cascade_transmittance_u` | Not in scope: uncertainty API (already propagates uncertainty) | — | — |
| `src/uncertain/film.rs::cascade_transmittance_propagate` | Not in scope: uncertainty API (already propagates uncertainty) | — | — |
| `src/uncertain/film.rs::slab_reflectance_u` | Not in scope: uncertainty API (already propagates uncertainty) | — | — |
| `src/uncertain/film.rs::slab_reflectance_propagate` | Not in scope: uncertainty API (already propagates uncertainty) | — | — |
| `src/uncertain/film.rs::slab_transmittance_u` | Not in scope: uncertainty API (already propagates uncertainty) | — | — |
| `src/uncertain/film.rs::slab_transmittance_propagate` | Not in scope: uncertainty API (already propagates uncertainty) | — | — |
| `src/uncertain/interface.rs::normal_index_u` | Not in scope: uncertainty API (already propagates uncertainty) | — | — |
| `src/uncertain/interface.rs::normal_index_propagate` | Not in scope: uncertainty API (already propagates uncertainty) | — | — |
| `src/uncertain/interface.rs::fresnel_reflection_u` | Not in scope: uncertainty API (already propagates uncertainty) | — | — |
| `src/uncertain/interface.rs::fresnel_reflection_propagate` | Not in scope: uncertainty API (already propagates uncertainty) | — | — |
| `src/uncertain/interface.rs::fresnel_transmission_u` | Not in scope: uncertainty API (already propagates uncertainty) | — | — |
| `src/uncertain/interface.rs::fresnel_transmission_propagate` | Not in scope: uncertainty API (already propagates uncertainty) | — | — |
| `src/uncertain/interface.rs::interface_reflectance_u` | Not in scope: uncertainty API (already propagates uncertainty) | — | — |
| `src/uncertain/interface.rs::interface_reflectance_propagate` | Not in scope: uncertainty API (already propagates uncertainty) | — | — |
| `src/uncertain/interface.rs::interface_transmittance_u` | Not in scope: uncertainty API (already propagates uncertainty) | — | — |
| `src/uncertain/interface.rs::interface_transmittance_propagate` | Not in scope: uncertainty API (already propagates uncertainty) | — | — |
| `src/uncertain/interface.rs::rough_reflection_u` | Not in scope: uncertainty API (already propagates uncertainty) | — | — |
| `src/uncertain/interface.rs::rough_reflection_propagate` | Not in scope: uncertainty API (already propagates uncertainty) | — | — |
| `src/uncertain/interface.rs::debye_waller_reflection_u` | Not in scope: uncertainty API (already propagates uncertainty) | — | — |
| `src/uncertain/interface.rs::debye_waller_reflection_propagate` | Not in scope: uncertainty API (already propagates uncertainty) | — | — |
| `src/uncertain/interface.rs::rough_transmission_u` | Not in scope: uncertainty API (already propagates uncertainty) | — | — |
| `src/uncertain/interface.rs::rough_transmission_propagate` | Not in scope: uncertainty API (already propagates uncertainty) | — | — |
| `src/uncertain/interface.rs::rough_interface_reflectance_u` | Not in scope: uncertainty API (already propagates uncertainty) | — | — |
| `src/uncertain/interface.rs::rough_interface_reflectance_propagate` | Not in scope: uncertainty API (already propagates uncertainty) | — | — |
| `src/uncertain/optics.rs::quarter_wave_thickness_u` | Not in scope: uncertainty API (already propagates uncertainty) | — | — |
| `src/uncertain/optics.rs::quarter_wave_thickness_propagate` | Not in scope: uncertainty API (already propagates uncertainty) | — | — |
| `src/uncertain/optics.rs::bragg_reflectance_u` | Not in scope: uncertainty API (already propagates uncertainty) | — | — |
| `src/uncertain/optics.rs::bragg_reflectance_propagate` | Not in scope: uncertainty API (already propagates uncertainty) | — | — |
| `src/uncertain/optics.rs::ideal_ar_index_u` | Not in scope: uncertainty API (already propagates uncertainty) | — | — |
| `src/uncertain/optics.rs::ideal_ar_index_propagate` | Not in scope: uncertainty API (already propagates uncertainty) | — | — |
| `src/uncertain/optics.rs::quarter_wave_ar_reflectance_u` | Not in scope: uncertainty API (already propagates uncertainty) | — | — |
| `src/uncertain/optics.rs::quarter_wave_ar_reflectance_propagate` | Not in scope: uncertainty API (already propagates uncertainty) | — | — |
| `src/uncertain/optics.rs::bragg_bandwidth_u` | Not in scope: uncertainty API (already propagates uncertainty) | — | — |
| `src/uncertain/optics.rs::bragg_bandwidth_propagate` | Not in scope: uncertainty API (already propagates uncertainty) | — | — |
| `src/uncertain/optics.rs::v_coat_thicknesses_u` | Not in scope: uncertainty API (already propagates uncertainty) | — | — |
| `src/uncertain/optics.rs::v_coat_thicknesses_propagate` | Not in scope: uncertainty API (already propagates uncertainty) | — | — |
| `src/uncertain/optics.rs::rho_from_angles_u` | Not in scope: uncertainty API (already propagates uncertainty) | — | — |
| `src/uncertain/optics.rs::rho_from_angles_propagate` | Not in scope: uncertainty API (already propagates uncertainty) | — | — |
| `src/uncertain/optics.rs::ellipsometric_nsc_u` | Not in scope: uncertainty API (already propagates uncertainty) | — | — |
| `src/uncertain/optics.rs::ellipsometric_nsc_propagate` | Not in scope: uncertainty API (already propagates uncertainty) | — | — |
| `src/uncertain/optics.rs::ellipsometric_angles_u` | Not in scope: uncertainty API (already propagates uncertainty) | — | — |
| `src/uncertain/optics.rs::ellipsometric_angles_propagate` | Not in scope: uncertainty API (already propagates uncertainty) | — | — |
| `src/uncertain/optics.rs::pseudo_dielectric_u` | Not in scope: uncertainty API (already propagates uncertainty) | — | — |
| `src/uncertain/optics.rs::pseudo_dielectric_propagate` | Not in scope: uncertainty API (already propagates uncertainty) | — | — |
| `src/uncertain/optics.rs::pseudo_dielectric_from_angles_u` | Not in scope: uncertainty API (already propagates uncertainty) | — | — |
| `src/uncertain/optics.rs::pseudo_dielectric_from_angles_propagate` | Not in scope: uncertainty API (already propagates uncertainty) | — | — |
| `src/uncertain.rs::new` | Not in scope: uncertainty API (already propagates uncertainty) | — | — |
| `src/uncertain.rs::exact` | Not in scope: uncertainty API (already propagates uncertainty) | — | — |
| `src/uncertain.rs::value` | Not in scope: uncertainty API (already propagates uncertainty) | — | — |
| `src/uncertain.rs::std_dev` | Not in scope: uncertainty API (already propagates uncertainty) | — | — |
| `src/uncertain.rs::new_u` | Not in scope: uncertainty API (already propagates uncertainty) | — | — |

## Seam definitions and domain edges

A seam is a formula branch, a phase wrap, an absolute value, or a change between propagating
and evanescent waves. There are no internal optical data tables or clamps in the in-scope
functions. Source locators below name the local functions, not a publication.

- S0: `angles::brewster_angle`, `ellipsometry::rho_from_angles`, `ellipsometric_nsc`,
  `quarterwave::ideal_ar_index`, `quarter_wave_ar_reflectance`: smooth on the stated open
  domains. Zero psi is a one-sided boundary, with a smooth analytic extension. No internal seam.
- S1: `angles::critical_angle`: the factored-gap versus scaled-gap branch has identical
  mathematical values and derivatives (step 0, slopes equal). It selects a representable
  algebraic form at overflow/underflow. At transmitted=incident, the valid-side angle tends
  to pi/2 with slope +infinity with respect to transmitted. The other side is `NoValue`.
- S2: `angles::refraction_angle`: at incident sin(angle)=transmitted, angle tends to pi/2
  with slope +infinity with respect to angle from below; above is `NoValue`.
- S3: `angles::tir_phase_shifts`, `tir_phase_difference`, `penetration_depth`: the critical
  angle is an excluded domain edge. Both phases approach 0 with slope -infinity from above;
  the p-minus-s difference also has slope -infinity. Penetration depth approaches +infinity,
  slope -infinity. Below is `NoValue`. At grazing incidence the phases tend to -pi; the
  difference tends to 0 and depth remains finite, but the endpoint is excluded.
- S4: `interface::normal_index` and its callers: lossless k=0, xi=n is a square-root branch
  point. q is continuous, with unbounded one-sided derivatives of Re q below and Im q above.
  Positive absorption k>0 smooths this seam. Uncertainty calls treat the multidimensional
  critical point as no-slope when its two-standard-deviation neighborhood is reached;
  exact measured calls still return the plain value with zero standard deviation.
  `internal_transmittance` changes from 1 below
  to exp(-4 pi d sqrt(xi^2-n^2)/wavelength) above: step 0, slopes 0 and -infinity for d>0.
  `film_phase_thickness` multiplies q by 2 pi d/wavelength, preserving its seam.
- S5: Fresnel, film and slab functions inherit S4 at each lossless medium's critical xi.
  Individual interface amplitudes have zero step but generally unbounded slopes.
  In a finite film, the internal q branch can cancel in the complete solution: its
  mathematical limit can be smooth even though the Airy expression at exactly q=0
  gives a zero denominator and the current call returns `NoValue`. A distribution
  crossing that point must retain this possible error outcome. For a single interface
  ni=1.5, nt=1, s polarization and xi=1, reflected power has step 0, slopes +infinity and 0;
  transmitted power has step 0, slopes -infinity and 0. Multilayer resonances are smooth
  unless their denominator vanishes (then `NoValue`). Reflection zeros are smooth for
  power, but phase at a zero has no defined angle. No additional Airy formula branch.
- S6: rough functions inherit S5. The exact roughness=0 branch joins the exponential
  formula with step 0 and slopes 0 on both sides of its analytic extension. Only nonnegative
  roughness is accepted. Underflow of an exponential is a representability limit.
- S7: `ellipsometry::ellipsometric_angles`: Delta wraps at the negative real axis of
  r_p conj(r_s). Its signed step is -2 pi for increasing relative argument, +2 pi for
  increasing imaginary component across the negative axis. Psi is smooth there. At either
  coefficient zero, the call is `NoValue`; phase has no unique limit. Use circular statistics
  across the phase wrap, not a linear uncertainty interval.
- S8: pseudo dielectric functions have poles at r_s=0 or rho=-1; these have no finite step
  or two-sided finite slopes. Angle=0 and pi/2 are excluded edges. At psi=0 the angle form
  is smooth. These poles are domain exclusions rather than finite corners or jumps.
- S9: thickness and fringe functions have a square-root edge q=0: quarter-wave thickness
  diverges (+infinity slope with respect to xi), extremum wavelength tends to zero
  (-infinity slope), fringe thickness diverges. The other side is `NoValue`. Fringe
  wavelength_1=wavelength_2 is an excluded pole, with +infinity/-infinity slopes from
  below/above when wavelength_1 varies. Interference order is discrete, not a seam in a
  real uncertainty variable.
- S10: cascade denominator=0 is an excluded pole; approaching it can diverge, with no
  two-sided finite slopes or step. Endpoints 0 and 1 of power inputs are domain edges,
  not clamping branches. Slabs also inherit S4 and S5.
- S11: `quarterwave::bragg_reflectance`: pairs=0 uses the bare-interface formula; pairs is
  exact, so there is no derivative across this discrete branch. Its ambient.max(substrate)
  scaling has step 0 and equal slopes, both 0 at equality. For pairs>0 the tanh form is
  smooth, including high=low; with ambient=substrate its slopes are both 0 there.
- S12: `quarterwave::bragg_bandwidth`: abs(high-low) has a corner at equal indices,
  step 0, slopes -2/(pi low) and +2/(pi low) as high crosses low.
- S13: `quarterwave::v_coat_thicknesses`: let m=sqrt(ambient substrate),
  a=substrate-ambient, b=inner-m, c=m-outer, e=outer sqrt(substrate)-inner sqrt(ambient).
  bc>0, ae>=0, a!=0 selects a valid solution. bc=0 or a=0 is excluded except the all-equal
  branch. At e=0 with bc>0, both phases approach pi/2, thicknesses wavelength/(4 outer)
  and wavelength/(4 inner), generally with unbounded valid-side slopes. The other side
  is `NoValue`. The all-equal point returns those quarter-wave thicknesses, but nearby
  unequal indices may have no solution or path-dependent limits. Thus no universal
  two-sided slope or step exists there. Treat a distribution crossing a solution boundary
  as a possible error outcome, not a finite propagated standard deviation.

## Algebraic representation branches

The complex square-root implementation selects x>=0 versus x<0 and rescales when
max(abs(x),abs(y)) exceeds MAX/4. Smith division selects abs(real denominator)>=
abs(imaginary denominator). Away from a zero or the complex negative-real branch cut,
these are equal algebraic representations: their mathematical value step is 0 and
their one-sided slopes agree, so the rule classifies them as corners (smooth joins).
The forward optical root for passive indices never crosses the negative-real cut
through negative absorption; at k=0 the propagating/evanescent branch is S4.
These internal helper branches introduce rounding differences, not new physical regimes.
The rescaled critical-angle formula in S1 has the same interpretation. The discrete
polarization and roughness-formula selector choose different public functions; no
uncertainty slope is taken across a discrete choice.

## Calculated seam values

mpmath 1.3.0, 50 decimal digits. The generator uses the equations above, not
calls into the Rust library. Values are printed to 18 significant digits. For the singular
q derivatives the finite probes are xi=n +/- 1e-30; they grow without bound as the probe
shrinks. The exact limiting value step is zero. Other rows are exact analytic limits.
A step at most 1% of the chosen typical output std_dev is classified as **corner**;
this rule also calls a smooth join a corner. A larger step is a **jump**. These typical
std_dev values (0.001 dimensionless or radians; 1 length unit for thickness) are explicit
illustrative caller assumptions, not promises about an instrument. Every continuous
in-scope seam listed above has step 0, hence corner for either typical std_dev. A domain
error has no numeric step and cannot be assigned either numeric classification.

| Seam and representative slice | Absolute value step | Left slope | Right slope | Typical output std_dev | Result |
|---|---:|---:|---:|---:|---|
| S12: high crosses low=1.5 | 0.0 | -0.424413181578387562 | 0.424413181578387562 | 0.001 | corner |
| S7: arg(-1+i y), y crosses 0 | 6.28318530717958648 | -1.0 | -1.0 | 0.001 | jump |
| S6: roughness=0 (analytic extension) | 0.0 | 0.0 | 0.0 | 0.001 | corner |
| S11: ambient crosses substrate=1.5, pairs=0 | 0.0 | 0.0 | 0.0 | 0.001 | corner |
| S11: high crosses low=1.5, pairs=4, ambient=substrate=1 | 0.0 | 0.0 | 0.0 | 0.001 | corner |
| S4: Re q at xi=n=1.5 | 0.0 | -866025403784438.647 | 0.0 | 0.001 | corner |
| S4: Im q at xi=n=1.5 | 0.0 | 0.0 | 866025403784438.647 | 0.001 | corner |

The following probes approach excluded domain edges at distance 1e-20.
There is no numeric step to an error outcome. N/A denotes the invalid side.

| Edge and crossing variable | Value at valid probe | Left slope | Right slope | Result |
|---|---:|---:|---:|---|
| S1: transmitted -> incident=1.5 | 1.57079632667942657 | 5773502691.89625765 | N/A | domain edge |
| S2: angle -> critical, ni=1.5 nt=1 | 1.57079632664536174 | 7476743906.10610271 | N/A | domain edge |
| S3: s phase, angle -> critical | -2.6749612199056881e-10 | N/A | -13374806099.5284405 | domain edge |
| S3: p phase, angle -> critical | -6.01866274478779822e-10 | N/A | -30093313723.9389911 | domain edge |
| S3: phase difference, angle -> critical | -3.34370152488211012e-10 | N/A | -16718507624.4105506 | domain edge |
| S3: penetration depth, wavelength=550 | 585383288499.785481 | N/A | -2.92691644249892741e+31 | domain edge |
| S9: quarter-wave thickness, xi -> 1.5 | 793856620135.735426 | 3.96928310067867713e+31 | N/A | domain edge |
| S9: extremum wavelength, d=100 order=2 | 3.46410161513775459e-8 | -1732050807568.87729 | N/A | domain edge |
| S9: fringe wavelength_1 -> wavelength_2=550, q=1 | 1.5125e+25 | 1.5125e+45 | N/A | domain edge |
| S9: fringe wavelength_1 -> wavelength_2=550, q=1 | 1.5125e+25 | N/A | -1.5125e+45 | domain edge |
| S10: cascade denominator, internal -> 1, other inputs=1 | 5.0e+19 | 5.0e+39 | N/A | domain edge |
| S13: outer thickness, inner -> 3; ambient=1 outer=1.5 substrate=4 | 91.6666666634116792 | 162749374223.693199 | N/A | domain edge |
| S13: inner thickness on the same boundary | 45.8333333310083423 | 116249553001.645936 | N/A | domain edge |

The critical-edge phase, power and thickness limits in S1-S5 and S9 use the same square-root
as the q probes, so their infinite slopes denote mathematical limits rather than fabricated
finite estimates. Slopes are with respect to the crossing variable stated in the seam note;
all other inputs and discrete polarization are held fixed. There is no claim of a single
slope at a multidimensional singularity.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-thinfilm/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-thinfilm/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
