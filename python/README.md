# pyrmaththinfilm

pyrmaththinfilm calculates the optics of thin films in Python.
It is for scientists and engineers who design coatings, mirrors and optical stacks.
It uses the Fresnel equations and the transfer-matrix method for coherent and incoherent layers.
It also gives ellipsometry angles and CIELAB colour values.

## Install

```sh
pip install pyrmaththinfilm
```

The package needs Python 3.11 or later.
Wheels exist for Linux (x86_64 and aarch64), macOS (x86_64 and arm64) and Windows (AMD64).
A wheel has no runtime dependency.
Read the [install guide](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/python-install.md), the [wheel notes](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/python-wheels.md) and the [Python notes](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/python-notes.md).

## Example

```python
import pyrmaththinfilm as thinfilm

glass = complex(1.5, 0.0)
film = thinfilm.Layer(complex(1.38, 0.0), 99.6)
s = thinfilm.Polarization.S
print(f"{thinfilm.film_reflectance(s, 1.0, film, glass, 550.0, 0.3):.6f}")
print(f"{thinfilm.brewster_angle(1.0, 1.5):.6f}")
try:
    thinfilm.critical_angle(1.0, 1.5)
except thinfilm.NoValueError as error:
    print(error.kind_name)
```

```text
0.016403
0.982794
no_value
```

Thickness and wavelength use one length unit that you choose. Angles are in radians.

## What you can calculate

Each function also has an `_f32` form for single precision.

- Angles: `brewster_angle`, `critical_angle`, `refraction_angle`, `tir_phase_shifts`, `tir_phase_difference`, `penetration_depth`.
- One interface: `fresnel_reflection`, `fresnel_transmission`, `interface_reflectance`, `interface_transmittance`.
- Rough interfaces: `rough_reflection`, `debye_waller_reflection`, `rough_transmission`, `rough_interface_reflectance`.
- Single films: `film_reflection`, `film_transmission`, `film_reflectance`, `film_transmittance`, `film_phase_thickness`, `film_extremum_wavelength`, `film_thickness_from_fringes`.
- Incoherent layers: `internal_transmittance`, `cascade_reflectance`, `cascade_transmittance`, `slab_reflectance`, `slab_transmittance`, `incoherent_stack_reflectance`, `incoherent_stack_transmittance`, `incoherent_stack_absorptance`.
- Coatings and mirrors: `quarter_wave_thickness`, `bragg_reflectance`, `bragg_bandwidth`, `ideal_ar_index`, `quarter_wave_ar_reflectance`, `v_coat_thicknesses`.
- Multilayer stacks: `stack_reflection`, `stack_transmission`, `stack_reflectance`, `stack_transmittance`, `stack_absorptance`, `stack_layer_absorptance`, `stack_layer_absorptances`, `stack_flux_at`, `stack_absorption_density`.
- Ellipsometry: `ellipsometric_angles`, `stack_ellipsometric_angles`, `pseudo_dielectric`, `rho_from_angles`, `ellipsometric_nsc`, `pseudo_dielectric_from_angles`.
- Colour: `tristimulus`, `chromaticity`, `cielab`, `xyz_from_cielab`, `cielch`, `delta_e76`, `delta_e2000`. Colour weights are inputs that you supply.
- Other: `normal_index`.

## Errors and number types

A failed call raises a subclass of `ThinfilmError`.
`InvalidInputError` means an input is outside its domain. It is also a `ValueError`.
`NoValueError` means the input is valid but the result is undefined. It is also an `ArithmeticError`.
`NullPointerError`, `PanicError` and `UnknownError` report internal failures.
`LibraryNotFoundError` is an `OSError`. It means the native library is missing.
An error has the attributes `status`, `kind`, `kind_name`, `name` and `reason`.

Real inputs accept Python `int` and `float`.
Complex inputs accept Python `complex` or `Complex`.
A layer is a `Layer` or an `(index, thickness)` pair. A stack has at most 64 layers.
Real results are Python `float` values. Complex results are `Complex` values.

## Accuracy

The test suite compares results with the mpmath library at 60 digits.
It also checks properties, for example R + T = 1 for lossless layers.
The tolerance of each check is a small multiple of machine epsilon: 2^-52 for f64 and 2^-23 for f32.
The validation report lists the measured values.
See the [validation report](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/validation-report.json).
Full documentation: [docs/python.md](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/python.md).

## Rust core

The package calls the Rust crate [ricemath-thinfilm](https://crates.io/crates/ricemath-thinfilm).

## Licence

MIT OR Apache-2.0
