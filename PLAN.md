# PLAN: ricemath-thinfilm

Status 2026-12-01: 0.1.0 ready for the owner's publish. All rows below are done; nothing is published.
Plan source: the owner's `ricemathplan` directory
(domains/wave-acoustics-optics.md row WAVE-3; 20-investigation-results-2026-11-21.md, the licence check
of `tmm`; 08-owner-decisions.md decision D13; 14-citations-and-validation.md;
29-lint-standard-and-refactory.md).

## Why this crate (plan row WAVE-3: "Byrnes' tmm (license check)")

1. The plan survey found no Rust crate for thin-film optics; the Python package `tmm` (MIT) is the
   reference tool. This crate is written from the mathematics, not ported, so the licence check of `tmm`
   does not limit it.
2. `no_std`, `f32` and no allocation put coating and sensor calculations on instruments and
   microcontrollers (a stack is a caller slice), where the Python packages cannot run.
3. The Airy recursion from the substrate up is stable for thick absorbing layers, where the textbook
   transfer matrix (also in many tools) overflows; the fixtures prove it.
4. Each function has generated fixtures (mpmath at 60 digits, two independent routes, tolerances
   measured for the stated method) and states its provenance per function.
5. It is the base of later language bindings, calculator pages and the optical-materials crate
   (WAVE-6) of the ricemath catalog.

## Scope of release 0.1

Thin-film optics for `f32` and `f64`, `s` and `p` polarization at any angle of incidence, complex
indices of absorbing media:

- One interface (seed): the normal index `q = N cos(theta)`, the Fresnel coefficients `r` and `t`, the
  reflectance and the transmittance.
- One film: the Airy formula (`r`, `t`, `R`, `T`).
- A coherent stack of any number of layers (a caller slice): `r`, `t`, `R`, `T` and `A = 1 - R - T`.
- Incoherent layers: the internal transmittance, the incoherent cascade of two surfaces, a bare thick
  slab (`R`, `T`).
- Ellipsometry: `psi` and `delta`, the pseudo dielectric function of the two-phase model.
- Angles: Brewster, critical, refraction.
- Colour of a film: tristimulus values with caller weights, chromaticity, CIELAB.
- Quarter-wave design: the quarter-wave thickness, the reflectance of a quarter-wave mirror at its
  design wavelength, the width of its high-reflectance band.

Owner rules: licence `MIT OR Apache-2.0`, copyright holder Kevin J. Rice; all transcendental math through
`libm`; `no_std` with the default feature `std`; no allocation; no unsafe code; `publish = false` until the
owner publishes; no dependency on another ricemath crate; dependency `libm` only, no dev-dependency; lint
standard v1 from the first commit.

Adjustments to the plan row WAVE-3 (2026-12-01):

1. "Coherent/incoherent": 0.1 has coherent stacks and a bare incoherent slab plus the general cascade of
   two surfaces. A mixed stack (coherent films on both sides of an incoherent layer, as in `tmm`'s
   `inc_tmm`) is later: it needs the coefficients from inside an absorbing medium, whose definition is a
   choice for the owner (O2).
2. "vs wavelength and angle": each function takes one wavelength and one angle; a sweep is a loop of the
   caller (no allocation). Dispersion models (Sellmeier, Cauchy, Drude-Lorentz) and index data are the
   crate `ricemath-materials-optical` (WAVE-6); here an index is a caller value.
3. "Color of films": 0.1 holds no CIE table. The caller gives the weights (colour-matching function x
   illuminant x step); the crate sums them and gives chromaticity and CIELAB. sRGB and other display
   spaces are later (their matrices are values of a standard).
4. The absorption in each layer and the field profile in the stack (`tmm`'s position-resolved
   absorption) are later: 0.1 has the total absorptance.
5. Units: the thickness and the wavelength in one caller unit; angles in radians; indices without unit.

Later, not in 0.1: mixed coherent/incoherent stacks; the absorption per layer and the field profile;
anisotropic and magneto-optic layers (4x4 matrices); rough interfaces; dispersion models and index data
(WAVE-6); sRGB; sweeps over wavelength and angle; unit types; the Python package (its own repository),
calculator pages, other languages, the platform matrix of the owner decision of 2026-11-28 (a
row of its own after 0.1).

## Design points

| # | Point |
|---|---|
| C1 | A sealed trait `Float`, implemented for `f32` and `f64` only, with the constants (`ZERO`, `ONE`, `TWO`, `HALF`, `PI`, `NAN`, `INFINITY`, `EPSILON`, `MAX`, `MIN_POSITIVE`, `MANTISSA_DIGITS`) and the operations (`abs`, `min`, `max`, `sqrt`, `cbrt`, `exp`, `ln`, `sin`, `cos`, `tanh`, `asin`, `atan2`, `hypot`, `is_nan`, `is_finite`, `is_sign_negative`, `from_f64`, `to_f64`). All except `abs`, `min`, `max`, the flags and the conversions go through `libm`. |
| C2 | Optics model: time factor `exp(-i omega t)`; a complex index `N = n + i k` with `n > 0`, `k >= 0` (a passive medium); the ambient (incident) medium is lossless with a real index; the tangential index `xi = n0 sin(theta0)`; the normal index `q = sqrt(N^2 - xi^2)` with `Im q > 0`, or `Re q >= 0` when `Im q = 0`; the `p` convention of Born and Wolf (`r_p = -r_s` at normal incidence); `T` is the ratio of the normal energy fluxes. |
| C3 | `Error` (one `#[non_exhaustive]` enum, `Display`, `core::error::Error`): `InvalidInput { name, reason }`, `NoValue { reason }`. Inputs are checked first, in the order of the arguments; the name is the name of the argument (a layer of a slice: `layers`). Helpers: `crate::error::{invalid, no_value, check_finite, check_non_negative, check_positive, check_index, value, value_complex}`. A check that only one module needs (an angle, `[0, 1]`, a slice) is written in that module. |
| C4 | `Complex<T>` (`src/complex.rs`): plain sum, difference and product; Smith's division; the square root by the half-angle form with `hypot`; `cis(z) = exp(i z)`; `conj`, `scale`, `norm_sqr`, `abs`. The mirror of the generator follows these operations. |
| C5 | Shared input types (`src/types.rs`): `Polarization { S, P }`, `Layer { index, thickness }`. |
| C6 | No allocation: slices in (a stack, a spectrum), scalars, complex values or small arrays out (`[psi, delta]`, `[X, Y, Z]`, `[x, y]`, `[L*, a*, b*]`). |
| C7 | Stable forms, each stated in the stub doc: the factored normal index; the Airy recursion (no `e^(-i beta)`); unit vectors for `delta` and `hypot` for `psi`; `tanh` for the quarter-wave mirror; `atan2` for the angles and the band width; the linear segment of CIELAB without the cancellation of `116 f - 16`. |
| C8 | Accuracy. Each fixture row holds its bound: `|y - o| <= k eps scale` (`eps = 2^-52` or `2^-23`). `scale` is `|o| + sum of |a do/da|` over the numeric arguments (for a complex result `|z| + sum |a| |dz/da|`, the same for both parts; not over the exact count `pairs`; for `stack_absorptance` 2 is added). `k` is the smallest power of two at least 4 times the largest error of a float mirror of the stated method (`tools/oracle/mirror.py`, numpy, same type), at least 16, per function. Textbook forms fail the bounds in the hard cases (`tests/replay_guard.rs`). |
| C9 | Fixtures: one file pair `tests/fixtures/values.tsv` and `values_f32.tsv` for all 30 functions, columns `function variant args error o o_dec scale k x`. `args` holds the numeric arguments in the order of the signature (`;` between them; a complex argument `re;im`, a layer `re;im;thickness`, a slice spread out). The variant names the polarization (`s`, `p`), the part of a complex result (`re`, `im`, `s.re`, `p.im`) or the element of an array result; the helpers of `tests/common/` read it. |
| C10 | One public module per row (`film`, `stack`, `incoherent`, `ellipsometry`, `angles`, `color`, `quarterwave`), declared in the seed. A stub holds only its doc (row, signatures, spec name, method). Only the seed functions are re-exported at the crate root now; the report row adds the other re-exports, so no function row edits `src/lib.rs`. No dev-dependency; `tests/common/mod.rs` has one test that names every helper. |

## Sources and validation routes

No source text was read in the seed session, and nothing was downloaded: the formulas are written from
the relations of optics (`PROVENANCE.md`). Each spec cites its books with `read: none` and no locator. No
code of another thin-film library was read or copied; `tmm` is not installed.

| Route | What | Where |
|---|---|---|
| O | The closed form of each relation in mpmath at 60 digits (120 digits where a difference cancels); the transfer matrix of Abeles for a stack | `tools/oracle/formulas.py`, the `o` column |
| S | An independent mpmath calculation: the complex Snell angle, other algebraic forms of the coefficients, the Airy recursion (stack) or the transfer matrix (film), the series of the multiple reflections (`nsum`), a root search for the pseudo dielectric function, the transfer matrix of a quarter-wave stack. The generator stops when `|o - s| > 1e-35 max(|o|, scale) + 1e-80` (largest relative difference: about 3e-56) | the generator only |
| X | numpy float64 of the textbook forms (the transfer matrix, the cosine forms of the Fresnel coefficients, `asin` forms): a coarse check only. There is no independent thin-film package in the oracle environment (`tmm` is not installed). An `x` farther than `1e-6 max(scale, 1)` from `o`, or not finite, is dropped: 105 rows per file, all hard cases where the textbook matrix or power overflows | the `x` column |
| P | Properties: `R + T = 1` for lossless media, reciprocity, the Brewster and total reflection limits, the reduction of a stack to a film and to an interface, quarter-wave and half-wave films, the series limits of a slab, the white point of CIELAB | `tests/common/`, the test files |

Hard cases in the fixtures: a gold film and a gold layer in a stack of 3 um and 100 um (the textbook
matrix overflows in `f32` and `f64`; the transmittance underflows and is not written); a silver layer of
100 um; indices that differ by `2^-30`; tangential indices within `2^-40` of the index (near the
critical angle); grazing incidence (1.5 and 1.55 rad); a film of `1e-6` and a layer of `1e-5` length
units; a quarter-wave mirror of 100 and 2000 pairs (the textbook power overflows in `f32` and `f64`);
reflection coefficients of `1e-25` and `1e-160` (the squares underflow); a band width at the index
ratio `1e6`; XYZ of `1e-30` (CIELAB cancels); spectra with values `1e30` and `1e-30`.

## Fixture rule for the rows

The rows of 0.1 may NOT change a fixture, the generator or `tests/common/`. The tolerances of the stub
functions are set from a float mirror of the stated method, not from the code of the row. If a row cannot
meet a tolerance with a correct method, the author does not change the fixture and writes in the commit
message: the function, the fixture rows (variant, arguments), the largest measured error in units of the
fixture bound, and the method used. The owner then decides on a new generator run.

## Rows

| Row (key tail) | Content | Depends on | Status |
|---|---|---|---|
| seed | Shared API, `interface`, oracle, fixtures, stubs, specs, lint standard v1, gate | - | done |
| SINGLE-FILM-AIRY-FORMULA | `film`: 4 functions | - | done |
| COHERENT-MULTILAYER-STACK | `stack`: 5 functions | - | done |
| INCOHERENT-THICK-SLAB | `incoherent`: 5 functions | - | done |
| ELLIPSOMETRIC-ANGLES-AND-PSEUDO-DIELECTRIC | `ellipsometry`: 2 functions | - | done |
| BREWSTER-CRITICAL-AND-REFRACTION-ANGLES | `angles`: 3 functions | - | done |
| FILM-COLOR-TRISTIMULUS-AND-CIELAB | `color`: 3 functions | - | done |
| QUARTER-WAVE-AND-BRAGG-MIRROR | `quarterwave`: 3 functions | - | done |
| ROOT-RE-EXPORTS-AND-VALIDATION-REPORT | Root re-exports, `examples/validation_report.rs`, `docs/validation-report.json`, gate step | all rows above | done |
| RELEASE-0-1-DRY-RUN | README table, CHANGELOG, PLAN status, version 0.1.0, `docs/release-checklist-0.1.md` (the owner publishes) | report row | done |
| C-LIBRARY-1 to -7 | C library `capi/`: C functions for all 30 functions in f64 and f32, error details, generated header, C test, fixture replay through C, thread test, docs/c-api.md | RELEASE-0-1-DRY-RUN | done |
| THINFILM-WASM-1 to -5 | WebAssembly module `wasm/`, JavaScript wrapper `wasm/js/`, gate step with fixture replay under Node, docs/wasm.md and example | C-LIBRARY-1 to -7 | done |
| THINFILM-PYTHON-1 to -4 | Python package `python/`: ctypes API in f64 and f32, fixture replay, thread test, checked example and docs/python.md | C-LIBRARY-1 to -7 | done |

Each function row edits only its own module file and spec file and creates its own test file, so the
seven rows without a dependency run in parallel without conflicts.

## Open decisions for the owner

- O1: route X is numpy float64 of the textbook forms only; an independent package (`tmm`, MIT) could be
  installed in the oracle environment for a stronger route X. Install it, or keep the coarse route.
- O2: a mixed coherent/incoherent stack needs the reflectance and the transmittance seen from inside an
  absorbing layer; 0.1 uses the flux definition of `crate::interface` for the bare slab. Choose the
  definition for the mixed stack (later release).
- O3: colour: the crate holds no CIE table (terms of the CIE data not checked); the caller gives the
  weights. Decide whether a later release carries a CIE table (licence check first).

## Not measured or not done in the seed

- All 30 implemented functions now meet their fixture bounds; measured errors are recorded in
  `docs/validation-report.json`. The seed replay guard checks the oracle and textbook-form failures.
  The float mirror uses the C library of the host; the crate uses `libm`.
- No comparison with a published table of film reflectances (no source was read, nothing downloaded).
- The no_std build for `thumbv7em-none-eabihf` is a gate step; `cargo test --no-default-features` runs
  the no_std mode on the host.
- The MSRV (1.85) is declared and kept by clippy's `incompatible_msrv` lint; no 1.85 toolchain build.
- No CI workflow file: adding one is an owner step.
- Speed is not measured.
