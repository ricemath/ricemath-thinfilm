# Pure Go library

`go/` is a pure Go port of every public function in the Rust crate. Package
`thinfilm` supports `float32` and `float64` and uses the standard library only.
It has no cgo dependency and is not published.

## Status

| Part | Content | Status |
|---|---|---|
| 1 | Module, floating-point helpers, complex values, layers and errors | done |
| 2 | Interface and rough-interface functions | done |
| 3 | Angles and total internal reflection | done |
| 4 | Colour and quarter-wave design | done |
| 5 | Film functions | done |
| 6 | Coherent and incoherent stacks | done |
| 7 | Ellipsometry and complete public-function coverage | done |
| 8 | This document and checked examples | done |
| 9 | cgo package | planned |

## Use

Use Go 1.24 or newer. The module path is
`github.com/ricemath/ricemath-thinfilm-rust/go`; the package name is `thinfilm`.
Until publication, use a local clone. In your application's `go.mod`, require
the module and replace it with the clone's `go/` directory (change the path):

```go.mod
require github.com/ricemath/ricemath-thinfilm-rust/go v0.0.0

replace github.com/ricemath/ricemath-thinfilm-rust/go => /path/to/ricemath-thinfilm-rust/go
```

Import it with:

```go
import "github.com/ricemath/ricemath-thinfilm-rust/go"
```

The example bodies below belong in a function, with `fmt` and, for the error
example, `errors` imported from the standard library.

## API

The 58 optical functions return a result and an `error`, except
`StackLayerAbsorptances`, which fills the caller's output slice and returns
only an `error`. A nil error means success. Check the error before using a result.
Function arguments follow the Rust signatures, using slices for borrowed arrays.
Explicitly instantiate a generic function when its type cannot be inferred,
for example `thinfilm.BrewsterAngle[float32](1, 1.5)`.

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

Angles and phase thicknesses are in radians. Thickness, depth, roughness,
penetration depth and wavelength share a caller-chosen length unit. Refractive
indices, tangential indices, amplitudes, reflectance, transmittance and
absorptance are dimensionless. Absorption density is per caller length unit.
The incident medium is lossless; passive complex indices use `n + i*k`, with
`n > 0` and `k >= 0`. Layers run from ambient to substrate. Layer positions are
zero-based; layer errors name `layers`.

Colour weights and index data are caller inputs. `Tristimulus` returns relative
XYZ with Y = 100 for a perfect reflector; `Chromaticity` returns dimensionless
[x, y]. Lab, LCh and colour differences use CIELAB coordinates (hue in radians).
`BraggBandwidth` is a fractional width in design-wavelength / wavelength.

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

`ErrInvalidInput` and `ErrNoValue` are the two sentinels. Use
`errors.Is(err, thinfilm.ErrInvalidInput)` or
`errors.Is(err, thinfilm.ErrNoValue)` to classify errors, including wrapped errors.
Use `errors.As` with a `*thinfilm.InvalidInputError` or
`*thinfilm.NoValueError` variable to read details. `InvalidInputError` has
`Name` and `Reason`; `NoValueError` has `Reason`. Both implement `error` and
an `Is(error) bool` method. The marked example below shows both checks.

The error text formats match the Rust `Display` templates:

```text
invalid input {name}: {reason}
no value: {reason}
```

Inputs are checked in argument order. The first invalid argument supplies the
name; names use the Rust snake_case spelling. Valid inputs can still have no
finite result, for example a nonconvergent reflection series. Reason text is
provided by the particular check; use the sentinels and typed fields to handle
errors rather than parsing strings.

## Results and bits

Go functions take the steps of the Rust code. Go's `math` transcendental
functions are not the Rust `libm` algorithms, and the Go port computes the
`float32` transcendental operations in `float64` before converting back.
Results can differ in the last bits: Go results are not bit-identical to Rust.

The Go fixture tests hold every tested result within the tolerance of its
fixture row, using the same bounds as the Rust tests. The oracle bound is
`abs(result - oracle) <= k * eps * scale`, with `eps = 2^-52` for `float64`
and `eps = 2^-23` for `float32`. Each row supplies `k` and `scale`; the
independent textbook route is checked where the fixture supplies it.

Products that feed a sum are written `T(x*y) + z`. The explicit conversion
rounds the product so an architecture cannot fuse it with the sum into an FMA
(fused multiply-add). This preserves the intended sequence of rounding steps.

## Tests

Tests replay the generated files in `tests/fixtures/`: `values.tsv`,
`values_f32.tsv`, `complex.tsv` and `complex_f32.tsv`. They also replay the
`tests/data/` tables `rough`, `angles2`, `ar_design`, `color2`, `inc_stack`,
`layer_abs`, `profile` and `ellips2`, each with `.tsv` and `_f32.tsv` variants.
The generator sources and manifest remain the reference for fixture values.
Property tests cover limiting cases and error handling in both precisions.
`TestEveryRustFunctionHasAGoFunction` checks all 58 Rust functions against the
Go port map. `TestDocsGoNamesEveryFunction` uses that map to check this document.
`TestDocsGoHoldsTheExample` checks the marked code blocks and expected output,
and verifies that changing an output line reports the document line number.

Run the repository gate from the root:

```sh
tools/gate.sh
```

The Go steps use the following commands (from the root unless `cd go` is shown).
Optional tools run when installed; the race detector requires a C compiler.
The gate disables network module lookup with `GOPROXY=off` and uses the local
Go toolchain. The library has no `require` directive and no `go.sum`.

```sh
gofumpt -l go
goimports -l go
(cd go && go build ./... && go vet ./...)
(cd go && staticcheck ./...)
(cd go && golangci-lint run ./...) # reads go/.golangci.yml
(cd go && CGO_ENABLED=1 go test -race -count=1 ./...)
(cd go && CGO_ENABLED=1 go test -run '^$' -bench . -benchtime 1x ./...)
for pair in linux/arm64 darwin/arm64 windows/amd64 js/wasm linux/s390x; do
  (cd go && CGO_ENABLED=0 GOOS=${pair%/*} GOARCH=${pair#*/} go build ./...)
done
(cd go && CGO_ENABLED=0 GOOS=linux GOARCH=s390x go vet ./...)
```

The last target checks big-endian support. Cross builds check compilation;
they do not execute tests on those targets. Without a C compiler the gate uses
`CGO_ENABLED=0 go test -count=1 ./...` and the same benchmark command without
cgo. A successful full gate ends with `GATE GREEN`.

## Example

These bodies are copied from the marked regions of `go/example_test.go`.
The five executable examples use the first good row for their function in
`tests/fixtures/values.tsv`; the error example uses the first `normal_index`
`InvalidInput:index` row. Numbers print to 10 significant digits.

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
