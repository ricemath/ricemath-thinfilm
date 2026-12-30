# Release notes

## Unreleased

<!-- parts -->
- CI: the GitHub gate runs with corrected tool versions in the updated shared image.

- Pages: the pages for Kotlin, PHP, Swift and Visual Basic are in preparation. The Languages line links them, and `tools/gate.sh` runs the `gate.sh` of each folder when it exists.

- C library: the shared library names itself (SONAME `libricemath_thinfilm_capi.so` on Linux, install name `@rpath/libricemath_thinfilm_capi.dylib` on macOS), so a program finds it where it is installed, not in the build folder. The C archives are checked for this name and run from a folder with no build folder.

- Source package: `tools/python/build_sdist.sh OUT_FOLDER` builds the Python source package (gate and `wheels.yml` source job). It moves the `python/` copies of `LICENSE-MIT`, `LICENSE-APACHE` and `NOTICE` out before `maturin sdist` and puts them back at exit, because maturin stops when they are there. `tests/sdist_licence_copies.rs` checks the script and that no workflow runs `maturin sdist` directly.

- Licence: `NOTICE` now has the licence texts of the crates that compiled packages contain (libm, libc, once_cell, pyo3, pyo3-ffi, and the Rust standard library notice). `tools/third_party_notices.py --write` writes that section and the gate runs `--check`. libm is listed as MIT only. The wheel carries `LICENSE-MIT`, `LICENSE-APACHE` and `NOTICE` (`license-files` in `python/pyproject.toml`); the npm package and the C archive copy the same `NOTICE`, checked with `cmp` in their build steps.

- Tests: the C tests of `capi/tests/integration.rs` and `capi/tests/page_examples.rs` share one helper (`capi/tests/capi_library/mod.rs`). It builds the static library with `cargo build --offline --locked --release -p ricemath-thinfilm-capi` into `<repository>/target/capi-tests` and reads it from there, so the tests pass when `CARGO_TARGET_DIR` is set (Alpine and emulated CI jobs) and when it is not. `CARGO_BUILD_TARGET` is removed for that build. A failed build or nm error now shows its error text and the path. No test is deleted or skipped; no result changes.
- Gate: the "Ada: AUnit tests" step asks `gprls -P aunit` (not the test project) and exits 1 with a message naming AUnit when it is missing; a compile error in an Ada test source now stops the gate with the compiler's message instead of a SKIPPED line. `tests/ada_test_step.rs` runs the step with stub programs. No result changes.
- Tests: `capi/tests/integration.rs` reads the exported names of the C library through one helper (`capi/tests/nm_symbols/mod.rs`). The helper removes one leading `_` only for Apple targets and keeps the listing when nm exits with an error (Xcode nm). A missing symbol and an empty listing still fail; helper tests run on fixed Linux and macOS texts. No result, tolerance or test is changed or removed.
- CI: the package-test jobs (native, Alpine, emulated) of `release-ci.yml` find the one unpacked crate folder first, check that it holds `Cargo.toml`, and copy the number crate into that folder. The old `"$LIB_CRATE"-*` in `mkdir` made a folder whose name held a star. `tests/release_ci_crate_folder.rs` runs the three script blocks with `sh`. No result, tolerance or reference value changes.
- Package test: the gate and `release-ci.yml` (native, Alpine, emulated) now run `cargo test` in the unpacked crate package; tests that read files outside the package or start python3, node, Rscript, cobc or cargo are left out of `include` and still run in `tools/gate.sh`. C string comparison builds for `i8` and `u8` `c_char`. No result, tolerance or reference value changes.
- Gate: the "Ada: gnatcheck" step puts `$HOME/.local/opt/gnatcheck/gate-bin` at the front of PATH when that folder exists, and keeps the SKIPPED line when the tool is still missing. `ada/gnatcheck.rules` uses the rule `+RMetrics_Cyclomatic_Complexity:20` (the old name was unknown to the tool, so the limit was never checked). Five subprograms above 20 (`Film_Run`, `Slab_Run`, `Normal_Index`, `V_Coat_Thicknesses` twice) are split into nested helpers with the same order of calculation. No result, tolerance or public name changes.
- Rust API (for release 0.2.0; the package version does not change): `uncertain::{Measured, Warning, WarningKind, Uncertain, Unavailable, Field}` are now the shared types of `ricemath_core::measured`, and `uncertain::Fraction` is exported so that `Measured::from_fraction` can be used. `Measured::new` now returns the shared `ricemath_core::measured::UncertainError`; it converts into `uncertain::UncertainError` with `?`, with the same texts. No numeric result, C struct or other-language package changes.
- CI: the GitHub gate runs for pushes to `main`, `dev-*` and `release/**`, for tags and for pull requests; a push of a `task/...` branch no longer starts it. Newer runs of a branch cancel older ones, except tags and release branches.
- Docs: the colour functions cite free works (Ohno, NIST 2000; Sharma and Trussell 1997; W3C CSS Color 4; Sharma, Wu and Dalal 2005) instead of CIE 15, and the examples use the D65 white 95.0456, 100, 108.9058. No result changes.
- Gate: new step runs `tests/test_ada_uncertainty_coverage.py` (`--self-test`, `--check`, `--check-copy-removed`); a missing Ada uncertainty form, or an old exception, fails the gate.
- Ada: every function with an uncertain form in the C header has one in Ada; the exception list (`ADA_EXCEPTIONS` in `tests/test_ada_uncertainty_coverage.py`) is empty. `docs/ada.md` describes the forms.
- Gate: a failed "Ada: gnatcheck" step prints each finding (file, line, column and rule text) from `target/ada/lib/gnatcheck.out`, and deletes an old `gnatcheck.out` first. Rules, limits and exemptions do not change.
- Ada: uncertain forms of `Slab_Reflectance`, `Slab_Transmittance` (`Measured` inputs and a `Measured_Layer`, optional correlation `Rho`, `Slab_Measured_Result` with a 7-place gradient) and `V_Coat_Thicknesses` (`V_Coat_Measured_Result`). Plain calls do not change. Every function with an uncertain form in the C header now has one in Ada.
- Ada: uncertain forms of `Interface_Transmittance`, `Normal_Index`, `Pseudo_Dielectric`, `Rough_Reflection`, `Rough_Transmission` and `Rough_Interface_Reflectance` (`Measured` and `Measured_Complex` inputs, optional correlation `Rho`). Plain calls do not change.
- Ada: `Fresnel_Reflection` and `Fresnel_Transmission` accept `Measured_Complex` and `Measured` inputs (optional correlation `Rho`) and give a `Complex_Measured_Result` (real part and imaginary part, each with a standard deviation and a gradient). Plain calls do not change.
- Ada: `Film_Phase_Thickness` accepts `Measured` ambient, `Measured_Complex` film index, thickness, wavelength and angle (optional correlation `Rho`) and gives a `Phase_Measured_Result` (real and imaginary part, each with a standard deviation and a 6-place gradient). Plain calls do not change.
- Ada: `Film_Reflection`, `Film_Transmission`, `Film_Reflectance` and `Film_Transmittance` accept `Measured` and `Measured_Complex` inputs (optional correlation `Rho`) and give a value, a standard deviation, an 8-place gradient and a note. Plain calls do not change.
- Ada: `Debye_Waller_Reflection` accepts `Measured_Complex` and `Measured` inputs (incident, transmitted, tangential index, wavelength, roughness; optional correlation `Rho`) and gives a `Rough_Complex_Measured_Result` (real and imaginary part, each with a standard deviation and a 7-place gradient). Plain calls do not change.
- Ada: `Measured_Complex` (real part, imaginary part, each with a standard deviation) and an uncertain `Interface_Reflectance` that takes it, with optional correlation `Rho`. Plain calls do not change.
- Tests: `cargo test` passes with Rust only. A test that needs `python3`, `bash`, `cc` or `nm` prints `SKIP:` and returns when the program is missing; `tools/gate.sh` sets `RICEMATH_REPO_TESTS=1`, so there a missing program fails the test.
- Ada: `Internal_Transmittance` accepts a `Measured_Layer` and `Measured` inputs (optional correlation `Rho`) and gives an `Internal_Measured_Result`. Plain calls do not change.
- Go: 15 more functions have a `U` form and a `Propagate` form (`NormalIndex`, the Fresnel, rough, film, slab, `EllipsometricNsc` and `VCoatThicknesses` families); they are replayed against `tests/data/uncertain_reference.tsv` and leave the exception list of `tests/go_uncertain_coverage.rs`.
- Go: every function with a `U` and `Propagate` form in the C header has one in `go/`, except 22 listed with a reason in `docs/uncertainty-scope.md`; `docs/go.md` gives a plain call and an uncertain call for each. The gate runs `tests/go_uncertain_coverage.rs`. Plain calls do not change.
- Ada: `Ellipsometric_Angles` and `Ellipsometric_Nsc` accept `Measured` inputs (optional correlation `Rho`) and give the value, the standard deviation, the gradient and the note. Plain calls do not change.
- Ada: `Bragg_Reflectance`, `Ideal_Ar_Index` and `Bragg_Bandwidth` accept `Measured` inputs (optional correlation `Rho`) and give a `Measured_Result`. Plain calls do not change.
- Python: `wheels.yml` builds a source package (it installs with no built C library) and wheels for free-threaded Python 3.14t; both are uploaded as `extra-...` artifacts and are not published. New feature `free-threaded` in `python/pyo3`; the default build does not change.
- C#: methods of the same name accept `Measured` inputs and give an `UncertainResult`; methods with the ending `Propagate` take spans and a correlation matrix. Plain calls do not change.

- C release: new archives for Windows on ARM64 and for x86-64-v3 and x86-64-v4 (Linux and Windows, built with `-fma` off and replayed against the baseline results). The normal archives do not change. See `docs/c-api.md`.
- R: the gate builds the package into a temporary library and runs the testthat tests; `r/README.md` is now a user page (install, example, errors, each function with inputs, units and result; the batch functions are listed as not offered).
- Documentation: new guide `docs/guide/numbers-with-an-uncertainty.md` with the plain and the uncertain call side by side, warnings, unavailable outputs and correlated inputs. README.md has a later section on it, and `docs/pages/functions.md` names the uncertain form, the limits and the jumps of each function in scope. Plain calls do not change.
- Excel add-in and XLL: 38 new functions with the suffix `_U` (for example `THINFILM.BREWSTER_ANGLE_U`). The arguments are the plain arguments, then one standard deviation for each measured input. The result has one row for each output: value, std_dev and note. Plain formulas do not change. `tools/excel/gen_uncertain.py` generates the code and the table in `docs/excel.md` and `docs/excel-xll.md`.
- Python: the functions accept numbers with the attributes `nominal` and `std_dev` for uncertain results (a result of the same kind, the usual record with an `unavailable` dictionary for several outputs, a `NearLimitWarning` that names the input). Plain calls do not change and no uncertainty package is imported. `python/README.md`, `docs/python.md` and the new `r/README.md` show the plain call and the uncertain call side by side.
- Java: each in-scope method has a same-name overload that takes `Measured` inputs and returns `UncertainResult` with value, standard deviation, gradient and `near_limit` warnings; plain calls do not change. New tests: `AmbiguityTest` and `ReplayTest`.
- MATLAB and Octave: the functions accept scalar structs with the fields `value` and `std_dev` for uncertain results (`value`, `std_dev`, `gradient`, `unavailable`; a `ricemath:thinfilm:near_limit` warning). Plain calls do not change.
- R: the in-scope functions accept S3 objects of the class `uncertain` (accessors `nominal`, `std_dev`, optional `covariance`, and the operators of the class). The result keeps correlations; a near limit raises a `ricemath_thinfilm_near_limit` warning that names the input; a jump gives NA and an `unavailable` entry. Plain calls do not change and `Imports` stays empty.
- COBOL: copybook `RMTHIN-UNCERTAIN` gives each in-scope function a `-U` entry, with the programs `RMUCALL` and `RMNOTE` and a note field (`near_limit` with the input, or `unavailable`). Plain calls do not change.
- Tests: `tests/uncertain_coverage.rs` checks that each function in scope has an uncertain call in Ada, Fortran and COBOL. Ada has the six angle functions only; the other Ada functions are listed in the test.
- Fortran: module `ricemath_thinfilm_uncertain` gives each in-scope function a generic name (the plain name) that also takes `measured` inputs, an optional correlation matrix and a note on each output. Plain calls and the module `ricemath_thinfilm` do not change.

- Fortran: user page `fortran/README.md` with install steps, an example with its real output, how to read an error and each function with inputs, units and result.

## 0.1.2 (2026-12-14)

- JavaScript: the functions accept { value, stdDev } records for uncertain results; plain calls do not change.
- Perl: the functions accept { value => ..., std_dev => ... } hash records for uncertain results; plain calls do not change.
- Ada: the angles package has an uncertain overload for each of its six functions (a `Measured` number for each input, a `Note` with an `Image`). Plain calls do not change. The other Ada packages follow in a later release.

## 0.1.1 (2026-12-09)

- Rust crate `ricemath-thinfilm` 0.1.1 on crates.io.
- Python package `pyrmaththinfilm` 0.1.1 on PyPI (2026-12-10). It calls the Rust library through `ctypes` and has every function in `f64` and `f32`.
- JavaScript and TypeScript package `@ricemath/thinfilm` 0.1.1 on npm (2026-12-11). It wraps a WebAssembly module and has every function in `f64` and `f32`.
- A C library (static and shared, with a header) in this repository, with every function in `f64` and `f32`. It is in no package registry. Build it from a checkout.
- Perl, MATLAB and Octave, and Excel pages in `docs/`. They are in this repository, in no package registry. Build them from a checkout.
- Go: not released. `go get` does not work yet. Build it from a checkout, as `docs/go.md` shows.

## 0.1.0 (2026-12-08)

- First release of the Rust crate on crates.io.
- Works with `f32` and `f64`, in `no_std`, with no memory allocation and no unsafe code. The results are the same on every platform.
- Errors are checked values: a bad input gives an error, not a wrong number.
- 30 functions at the crate root:
  - Angles: `brewster_angle`, `critical_angle`, `refraction_angle`.
  - Colour: `tristimulus`, `chromaticity`, `cielab`.
  - Ellipsometry: `ellipsometric_angles`, `pseudo_dielectric`.
  - Single film: `film_reflection`, `film_transmission`, `film_reflectance`, `film_transmittance`.
  - Thick layers: `internal_transmittance`, `cascade_reflectance`, `cascade_transmittance`, `slab_reflectance`, `slab_transmittance`.
  - Boundaries: `normal_index`, `fresnel_reflection`, `fresnel_transmission`, `interface_reflectance`, `interface_transmittance`.
  - Quarter-wave design: `quarter_wave_thickness`, `bragg_reflectance`, `bragg_bandwidth`.
  - Multilayer stacks: `stack_reflection`, `stack_transmission`, `stack_reflectance`, `stack_transmittance`, `stack_absorptance`.

Rust scalar interface uncertainty: checked measured inputs, analytic gradients, optional correlations, component availability, limit warnings and independent derivative references. Plain calls retain their signatures and result bits. The C release archive ships the optional header `ricemath_thinfilm_uncertain.h`, and `docs/c-api.md` has a section on it.
