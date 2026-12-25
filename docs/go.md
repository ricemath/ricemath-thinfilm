# Pure Go library

`go/` is a pure Go port of every public function in the Rust crate. Package `thinfilm` supports `float32` and `float64` and uses the standard library only. It has no cgo dependency and is not published.

## Status

| Part | Status |
|---|---|
| 1 | done |
| 2 | done |
| 3 | done |
| 4 | done |
| 5 | done |
| 6 | done |
| 7 | done |
| 8: document and checked examples | done |
| 9: cgo package | done |

## Use

Use Go 1.24 or later. The module path is `ricemath.com/thinfilm`.
The package name is `thinfilm`. Install it from the module proxy:

```sh
go get ricemath.com/thinfilm@latest
```

See the [Go module README](https://github.com/ricemath/ricemath-thinfilm/blob/HEAD/go/README.md)
for a complete program and installation details.

Import it with:

```go
import "ricemath.com/thinfilm"
```

The example bodies below belong in a function, with `fmt` and, for the error example, `errors` imported from the standard library.

## API

The 58 optical functions return a result and an `error`, except `StackLayerAbsorptances`, which fills the caller's output slice and returns only an `error`. A nil error means success. Check the error before using a result. Function arguments follow the Rust signatures, using slices for borrowed arrays. Explicitly instantiate a generic function when its type cannot be inferred, for example `thinfilm.BrewsterAngle[float32](1, 1.5)`.

| Rust type, variant or constant | Go name | Meaning |
|---|---|---|
| `Float`, `f32`, `f64` | `Float`, `float32`, `float64` | Type set `~float32 \| ~float64`; also accepts defined types with these underlying types |
| `Complex<T>` | `Complex[T]` | Fields `Re`, `Im`; Go built-in complex types are not used |
| `Complex::new`, `Complex::real` | `NewComplex`, `ComplexReal` | Constructors |
| `Complex::conj`, `Complex::norm_sqr`, `Complex::abs` | `Conj`, `NormSqr`, `Abs` | Complex methods |
| `Complex::scale`, `Complex::sqrt`, `Complex::cis`, `Complex::is_finite` | `Scale`, `Sqrt`, `Cis`, `IsFinite` | Complex methods |
| `Add`, `Sub`, `Mul`, `Div`, `Neg` implementations | `Add`, `Sub`, `Mul`, `Div`, `Neg` | Explicit complex arithmetic methods |
| `Layer<T>`, `Layer::new` | `Layer[T]`, `NewLayer` | Fields `Index`, `Thickness`; construction does not validate |
| `Polarization`, `Polarization::S`, `Polarization::P` | `Polarization`, `PolarizationS`, `PolarizationP` | Electric field normal to / parallel to the incidence plane |
| `Error` | `error` | Go's built-in interface |
| `Error::InvalidInput { name, reason }` | `InvalidInputError`, `ErrInvalidInput` | Typed error and sentinel |
| `Error::NoValue { reason }` | `NoValueError`, `ErrNoValue` | Typed error and sentinel |
| Crate version | `Version` | Library version string |

Angles and phase thicknesses are in radians. Thickness, depth, roughness, penetration depth and wavelength share a caller-chosen length unit. Refractive indices, tangential indices, amplitudes, reflectance, transmittance and absorptance are dimensionless. Absorption density is per caller length unit. The incident medium is lossless; passive complex indices use `n + i*k`, with `n > 0` and `k >= 0`. Layers run from ambient to substrate. Layer positions are zero-based; layer errors name `layers`.

Colour weights and index data are caller inputs. `Tristimulus` returns relative XYZ with Y = 100 for a perfect reflector; `Chromaticity` returns dimensionless [x, y]. Lab, LCh and colour differences use CIELAB coordinates (hue in radians). `BraggBandwidth` is a fractional width in design-wavelength / wavelength.

| Rust function | Go function |
|---|---|
| `brewster_angle` | `BrewsterAngle` |
| `critical_angle` | `CriticalAngle` |
| `refraction_angle` | `RefractionAngle` |
| `tir_phase_shifts` | `TirPhaseShifts` |
| `tir_phase_difference` | `TirPhaseDifference` |
| `penetration_depth` | `PenetrationDepth` |
| `tristimulus` | `Tristimulus` |
| `chromaticity` | `Chromaticity` |
| `cielab` | `Cielab` |
| `xyz_from_cielab` | `XyzFromCielab` |
| `cielch` | `Cielch` |
| `delta_e76` | `DeltaE76` |
| `delta_e2000` | `DeltaE2000` |
| `ellipsometric_angles` | `EllipsometricAngles` |
| `pseudo_dielectric` | `PseudoDielectric` |
| `stack_ellipsometric_angles` | `StackEllipsometricAngles` |
| `rho_from_angles` | `RhoFromAngles` |
| `ellipsometric_nsc` | `EllipsometricNsc` |
| `pseudo_dielectric_from_angles` | `PseudoDielectricFromAngles` |
| `film_reflection` | `FilmReflection` |
| `film_transmission` | `FilmTransmission` |
| `film_reflectance` | `FilmReflectance` |
| `film_transmittance` | `FilmTransmittance` |
| `film_phase_thickness` | `FilmPhaseThickness` |
| `film_extremum_wavelength` | `FilmExtremumWavelength` |
| `film_thickness_from_fringes` | `FilmThicknessFromFringes` |
| `internal_transmittance` | `InternalTransmittance` |
| `cascade_reflectance` | `CascadeReflectance` |
| `cascade_transmittance` | `CascadeTransmittance` |
| `slab_reflectance` | `SlabReflectance` |
| `slab_transmittance` | `SlabTransmittance` |
| `incoherent_stack_reflectance` | `IncoherentStackReflectance` |
| `incoherent_stack_transmittance` | `IncoherentStackTransmittance` |
| `incoherent_stack_absorptance` | `IncoherentStackAbsorptance` |
| `normal_index` | `NormalIndex` |
| `fresnel_reflection` | `FresnelReflection` |
| `fresnel_transmission` | `FresnelTransmission` |
| `interface_reflectance` | `InterfaceReflectance` |
| `interface_transmittance` | `InterfaceTransmittance` |
| `rough_reflection` | `RoughReflection` |
| `debye_waller_reflection` | `DebyeWallerReflection` |
| `rough_transmission` | `RoughTransmission` |
| `rough_interface_reflectance` | `RoughInterfaceReflectance` |
| `quarter_wave_thickness` | `QuarterWaveThickness` |
| `bragg_reflectance` | `BraggReflectance` |
| `ideal_ar_index` | `IdealArIndex` |
| `quarter_wave_ar_reflectance` | `QuarterWaveArReflectance` |
| `v_coat_thicknesses` | `VCoatThicknesses` |
| `bragg_bandwidth` | `BraggBandwidth` |
| `stack_reflection` | `StackReflection` |
| `stack_transmission` | `StackTransmission` |
| `stack_reflectance` | `StackReflectance` |
| `stack_transmittance` | `StackTransmittance` |
| `stack_absorptance` | `StackAbsorptance` |
| `stack_layer_absorptance` | `StackLayerAbsorptance` |
| `stack_layer_absorptances` | `StackLayerAbsorptances` |
| `stack_flux_at` | `StackFluxAt` |
| `stack_absorption_density` | `StackAbsorptionDensity` |

## Errors

`ErrInvalidInput` and `ErrNoValue` are the two sentinels. Use `errors.Is(err, thinfilm.ErrInvalidInput)` or `errors.Is(err, thinfilm.ErrNoValue)` to classify errors, including wrapped errors. Use `errors.As` with a `*thinfilm.InvalidInputError` or `*thinfilm.NoValueError` variable to read details. `InvalidInputError` has `Name` and `Reason`; `NoValueError` has `Reason`. Both implement `error` and an `Is(error) bool` method. The marked example below shows both checks.

The error text formats match the Rust `Display` templates:

```text
invalid input {name}: {reason}
no value: {reason}
```

Inputs are checked in argument order. The first invalid argument supplies the name; names use the Rust snake_case spelling. Valid inputs can still have no finite result, for example a nonconvergent reflection series. Reason text is provided by the particular check; use the sentinels and typed fields to handle errors rather than parsing strings.

## Results and bits

Go functions take the steps of the Rust code. Go's `math` transcendental functions are not the Rust `libm` algorithms, and the Go port computes the `float32` transcendental operations in `float64` before converting back. Results can differ in the last bits: Go results are not bit-identical to Rust.

The Go fixture tests hold every tested result within the tolerance of its fixture row, using the same bounds as the Rust tests. The oracle bound is `abs(result - oracle) <= k * eps * scale`, with `eps = 2^-52` for `float64` and `eps = 2^-23` for `float32`. Each row supplies `k` and `scale`; the independent textbook route is checked where the fixture supplies it.

Products that feed a sum are written `T(x*y) + z`. The explicit conversion rounds the product so an architecture cannot fuse it with the sum into an FMA (fused multiply-add). This preserves the intended sequence of rounding steps.

## Uncertainty

The plain functions above do not change: their names, signatures and results are the same as before. The `U` and `Propagate` functions are separate additions. Each `U` function takes `Measured` inputs (a value and a standard deviation) and returns a `Result` with `Value`, `StdDev` and `Gradient`. Each `Propagate` function takes slices of values and standard deviations, and a correlation matrix (`nil` for independent inputs).

| Plain call | Uncertain call |
|---|---|
| `thinfilm.BrewsterAngle(1.0, 1.5)` | `thinfilm.BrewsterAngleU(thinfilm.Exact(1.0), thinfilm.Measured[float64]{Value: 1.5, StdDev: 0.001})` |
| `thinfilm.CriticalAngle(1.5, 1.0)` | `thinfilm.CriticalAnglePropagate([]float64{1.5, 1.0}, []float64{0.001, 0.001}, nil)` |
| `thinfilm.RefractionAngle(1.0, 1.5, 0.5)` | `thinfilm.RefractionAngleU(thinfilm.Exact(1.0), thinfilm.Measured[float64]{Value: 1.5, StdDev: 0.001}, thinfilm.Exact(0.5))` |
| `thinfilm.TirPhaseDifference(1.5, 1.0, 0.9)` | `thinfilm.TirPhaseDifferenceU(thinfilm.Exact(1.5), thinfilm.Measured[float64]{Value: 1.0, StdDev: 0.001}, thinfilm.Exact(0.9))` |
| `thinfilm.PenetrationDepth(1.5, 1.0, 0.9, 550)` | `thinfilm.PenetrationDepthU(thinfilm.Exact(1.5), thinfilm.Measured[float64]{Value: 1.0, StdDev: 0.001}, thinfilm.Exact(0.9), thinfilm.Exact(550.0))` |
| `thinfilm.TirPhaseShifts(1.5, 1.0, 0.9)` | `thinfilm.TirPhaseShiftsU(thinfilm.Exact(1.5), thinfilm.Measured[float64]{Value: 1.0, StdDev: 0.001}, thinfilm.Exact(0.9))` |
| `thinfilm.QuarterWaveThickness(1.38, 550, 0)` | `thinfilm.QuarterWaveThicknessU(thinfilm.Measured[float64]{Value: 1.38, StdDev: 0.01}, thinfilm.Exact(550.0), thinfilm.Exact(0.0))` |
| `thinfilm.BraggReflectance(2.3, 1.45, 8, 1.0, 1.52)` | `thinfilm.BraggReflectanceU(thinfilm.Measured[float64]{Value: 2.3, StdDev: 0.01}, thinfilm.Exact(1.45), 8, thinfilm.Exact(1.0), thinfilm.Exact(1.52))` |
| `thinfilm.IdealArIndex(1.0, 1.52)` | `thinfilm.IdealArIndexU(thinfilm.Exact(1.0), thinfilm.Measured[float64]{Value: 1.52, StdDev: 0.005})` |
| `thinfilm.QuarterWaveArReflectance(1.0, 1.38, 1.52)` | `thinfilm.QuarterWaveArReflectanceU(thinfilm.Exact(1.0), thinfilm.Measured[float64]{Value: 1.38, StdDev: 0.01}, thinfilm.Exact(1.52))` |
| `thinfilm.BraggBandwidth(2.3, 1.45)` | `thinfilm.BraggBandwidthU(thinfilm.Measured[float64]{Value: 2.3, StdDev: 0.01}, thinfilm.Exact(1.45))` |
| `thinfilm.FilmExtremumWavelength(1.0, 1.45, 500, 0, 2)` | `thinfilm.FilmExtremumWavelengthU(thinfilm.Exact(1.0), thinfilm.Exact(1.45), thinfilm.Measured[float64]{Value: 500.0, StdDev: 1.0}, thinfilm.Exact(0.0), 2)` |
| `thinfilm.FilmThicknessFromFringes(1.0, 1.45, 0, 600, 500)` | `thinfilm.FilmThicknessFromFringesU(thinfilm.Exact(1.0), thinfilm.Exact(1.45), thinfilm.Exact(0.0), thinfilm.Measured[float64]{Value: 600.0, StdDev: 0.5}, thinfilm.Exact(500.0))` |
| `thinfilm.CascadeReflectance(0.04, 0.96, 0.04, 0.96, 0.04, 0.9)` | `thinfilm.CascadeReflectanceU(thinfilm.Measured[float64]{Value: 0.04, StdDev: 0.001}, thinfilm.Exact(0.96), thinfilm.Exact(0.04), thinfilm.Exact(0.96), thinfilm.Exact(0.04), thinfilm.Exact(0.9))` |
| `thinfilm.CascadeTransmittance(0.96, 0.04, 0.04, 0.96, 0.9)` | `thinfilm.CascadeTransmittanceU(thinfilm.Measured[float64]{Value: 0.96, StdDev: 0.001}, thinfilm.Exact(0.04), thinfilm.Exact(0.04), thinfilm.Exact(0.96), thinfilm.Exact(0.9))` |
| `thinfilm.InternalTransmittance(layer, 0.0, 550.0)` | `thinfilm.InternalTransmittanceU(thinfilm.Exact(1.5), thinfilm.Measured[float64]{Value: 0.001, StdDev: 0.0001}, thinfilm.Exact(1000.0), thinfilm.Exact(0.0), thinfilm.Exact(550.0))` |

Every function above has a `U` form and a `Propagate` form (the exact order or pair count stays a plain argument, as the signatures show). Each row gives a plain call and an uncertain call; the `Propagate` form takes the same values as slices. The functions without a form, and the reason for each, are in [the scope page](uncertainty-scope.md). `tests/go_uncertain_coverage.rs` runs in the gate and fails when a form is removed.

These 15 functions have a `U` form and a `Propagate` form in Go. A complex result is a `ComplexResult` with `Re` and `Im` (each a `Result`); a part with no finite slope is unavailable alone. A layer is given as its index parts (real, imaginary) and its thickness, each a `Measured` number. Functions with several outputs give an array of `Result`.

| Plain call | Uncertain call |
|---|---|
| `thinfilm.NormalIndex(n, xi)` | `thinfilm.NormalIndexU(nRe, nIm, xi)` |
| `thinfilm.FresnelReflection(p, ni, nt, xi)` | `thinfilm.FresnelReflectionU(p, niRe, niIm, ntRe, ntIm, xi)` |
| `thinfilm.FresnelTransmission(p, ni, nt, xi)` | `thinfilm.FresnelTransmissionU(p, niRe, niIm, ntRe, ntIm, xi)` |
| `thinfilm.InterfaceReflectance(p, ni, nt, xi)` | `thinfilm.InterfaceReflectanceU(p, niRe, niIm, ntRe, ntIm, xi)` |
| `thinfilm.RoughReflection(p, ni, nt, xi, wl, sigma)` | `thinfilm.RoughReflectionU(p, niRe, niIm, ntRe, ntIm, xi, wl, sigma)` |
| `thinfilm.DebyeWallerReflection(p, ni, nt, xi, wl, sigma)` | `thinfilm.DebyeWallerReflectionU(p, niRe, niIm, ntRe, ntIm, xi, wl, sigma)` |
| `thinfilm.RoughTransmission(p, ni, nt, xi, wl, sigma)` | `thinfilm.RoughTransmissionU(p, niRe, niIm, ntRe, ntIm, xi, wl, sigma)` |
| `thinfilm.RoughInterfaceReflectance(p, ni, nt, xi, wl, sigma)` | `thinfilm.RoughInterfaceReflectanceU(p, niRe, niIm, ntRe, ntIm, xi, wl, sigma)` |
| `thinfilm.FilmReflection(p, a, film, sub, wl, angle)` | `thinfilm.FilmReflectionU(p, a, nRe, nIm, d, subRe, subIm, wl, angle)` |
| `thinfilm.FilmTransmission(p, a, film, sub, wl, angle)` | `thinfilm.FilmTransmissionU(p, a, nRe, nIm, d, subRe, subIm, wl, angle)` |
| `thinfilm.FilmPhaseThickness(a, film, wl, angle)` | `thinfilm.FilmPhaseThicknessU(a, nRe, nIm, d, wl, angle)` |
| `thinfilm.SlabReflectance(p, a, slab, exit, wl, angle)` | `thinfilm.SlabReflectanceU(p, a, nRe, nIm, d, exit, wl, angle)` |
| `thinfilm.SlabTransmittance(p, a, slab, exit, wl, angle)` | `thinfilm.SlabTransmittanceU(p, a, nRe, nIm, d, exit, wl, angle)` |
| `thinfilm.EllipsometricNsc(psi, delta)` | `thinfilm.EllipsometricNscU(psi, delta)` (gives `[3]Result`) |
| `thinfilm.VCoatThicknesses(a, o, i, s, wl)` | `thinfilm.VCoatThicknessesU(a, o, i, s, wl)` (gives `[2]Result`) |

The `Propagate` form of each takes the values as one slice, the standard deviations as one slice and a correlation matrix (`nil` for independent inputs). Fresnel, rough, film and slab functions take the polarization first. An invalid input gives the same error as the plain function.

The Go replay test reads `tests/data/uncertain_reference.tsv` directly and checks the gradient and standard deviation of each ported function against it.

For a worked example, warnings, unavailable outputs and correlated inputs, read the [guide to numbers with an uncertainty](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/guide/numbers-with-an-uncertainty.md).

## Tests

Tests replay the generated files in `tests/fixtures/`: `values.tsv`, `values_f32.tsv`. They also replay the `tests/data/` tables `rough`, `tir`, `ar_design`, `color2`, `inc_stack`, `layer_abs`, `profile` and `ellips2`, each with `.tsv` and `_f32.tsv` variants. The generator sources and manifest remain the reference for fixture values. Property tests cover limiting cases and error handling in both precisions. `TestEveryRustFunctionHasAGoFunction` checks all 58 Rust functions against the Go port map. `TestDocsGoNamesEveryFunction` uses that map to check this document. `TestDocsGoHoldsTheExample` checks the marked code blocks and expected output, and verifies that changing an output line reports the document line number.

Run the repository gate from the root:

```sh
tools/gate.sh
```

The Go steps use the following commands (from the root unless `cd go` is shown). The gate requires the listed tools. The race detector requires a C compiler. The gate disables network module lookup with `GOPROXY=off` and uses the local Go toolchain. The library has no `require` directive and no `go.sum`.

```sh
gofumpt -l go
goimports -l go
(cd go && go build ./... && CGO_ENABLED=1 go vet -tags ricemath_capi ./...)
(cd go && staticcheck -tags ricemath_capi ./...)
(cd go && golangci-lint run --build-tags ricemath_capi ./...) # reads go/.golangci.yml
(cd go && CGO_ENABLED=1 go test -tags ricemath_capi -race -count=1 ./...)
(cd go && CGO_ENABLED=1 go test -tags ricemath_capi -run '^$' -bench . -benchtime 1x ./...)
for pair in linux/arm64 darwin/arm64 windows/amd64 js/wasm linux/s390x; do
  (cd go && CGO_ENABLED=0 GOOS=${pair%/*} GOARCH=${pair#*/} go build ./...)
done
(cd go && CGO_ENABLED=0 GOOS=linux GOARCH=s390x go vet ./...)
```

The last target checks big-endian support. Cross builds check compilation; they do not execute tests on those targets. The gate requires a C compiler. A successful run ends with `GATE GREEN`.

## Example

These bodies are copied from the marked regions of `go/example_test.go`. The four successful examples use the first good row for their function in `tests/fixtures/values.tsv`; the error example uses the first `normal_index` `InvalidInput:index` row. Numbers print to 10 significant digits.

```go
angle, err := thinfilm.BrewsterAngle(1.0, 1.5)
if err != nil {
	panic(err)
}
fmt.Printf("Brewster angle: %.10g rad\n", angle)
```

```go
_, err := thinfilm.NormalIndex(thinfilm.ComplexReal(0.0), 0.5)
fmt.Printf("Invalid input: %t\n", errors.Is(err, thinfilm.ErrInvalidInput))
var detail *thinfilm.InvalidInputError
if errors.As(err, &detail) {
	fmt.Printf("Argument: %s; reason: %s\n", detail.Name, detail.Reason)
}
fmt.Printf("Error: %v\n", err)
```

<!-- expected output of go/example_test.go -->

```text
Brewster angle: 0.9827937232 rad
Invalid input: true
Argument: index; reason: must be greater than 0
Error: invalid input index: must be greater than 0
```

## cgo package

The optional package `thinfilmcgo` returns Rust results through the C library.
Build the static library from the repository root before building Go code:

```sh
cargo build --release -p ricemath-thinfilm-capi
```

Import the package with:

```go
import thinfilmcgo "ricemath.com/thinfilm/cgo"
```

A C compiler and `CGO_ENABLED=1` are required. The package links the static
library at `target/release/libricemath_thinfilm_capi.a` and the system libraries
`dl`, `pthread` and `m`. The supplied link flags target a Unix host with those
libraries. Cross builds with `CGO_ENABLED=0` build only the package documentation;
its numerical entry points are unavailable in that mode.

The 30 optical functions exposed by the C header have `float64` entry points
with the pure Go names and `float32` entry points with the suffix `F32`. Inputs
and outputs use `thinfilm.Complex`, `thinfilm.Layer`, `thinfilm.Polarization`,
and fixed arrays. Invalid inputs and missing values return the pure Go typed
errors, usable with `errors.As` and `errors.Is`. Each call owns its C error
detail record, so concurrent calls have independent errors. C rejects invalid
polarization codes and limits a stack to 64 layers (`InvalidInputError` names
`layers_len` above that limit). Spectrum and weight slices must have equal
lengths. The package comment lists the optical functions available only in Go.

One run of `go test -run '^$' -bench . -benchtime 1x ./cgo/`, using the first
successful fixture row of each function, on Intel(R) Xeon(R) CPU @ 2.80GHz:

| Benchmark | ns/op |
|---|---:|
| BrewsterAngleGo | 7536 |
| BrewsterAngleCgo | 18071 |
| EllipsometricAnglesGo | 2300 |
| EllipsometricAnglesCgo | 11668 |

These single-iteration measurements include first-call overhead and are not
steady-state throughput estimates. Choose pure Go by default for deployment
without Rust or a C compiler and for cross compilation. Choose cgo when results
must have the exact Rust bits in the same precision; it adds a language-boundary
call and does not guarantee the same bits as the pure Go math implementation.
The agreement test checks both precisions against every generated fixture row
and reports equal-bit counts alongside the oracle tolerance checks.
