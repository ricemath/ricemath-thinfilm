// Package thinfilmcgo calls the Rust thin-film implementation through its C API.
// It requires cgo, a C compiler, and target/release/libricemath_thinfilm_capi.a;
// build the library with cargo build --release -p ricemath-thinfilm-capi first.
// It covers float64 and float32 optical functions using thinfilm.Complex,
// thinfilm.Layer, thinfilm.Polarization and the pure Go package's typed errors.
// Float32 entry points have the suffix F32. The C API limits stacks to 64 layers.
// The pure Go package thinfilm is the default and also supports cross builds.
// Functions available only in pure Go are:
// XyzFromCielab, Cielch, DeltaE76, DeltaE2000, StackEllipsometricAngles, RhoFromAngles,
// EllipsometricNsc, PseudoDielectricFromAngles, StackLayerAbsorptance,
// StackLayerAbsorptances, StackFluxAt, StackAbsorptionDensity,
// IncoherentStackReflectance, IncoherentStackTransmittance, IncoherentStackAbsorptance,
// TirPhaseShifts, TirPhaseDifference, PenetrationDepth, IdealArIndex,
// QuarterWaveArReflectance, VCoatThicknesses, FilmPhaseThickness, FilmExtremumWavelength,
// FilmThicknessFromFringes, RoughReflection, DebyeWallerReflection, RoughTransmission,
// RoughInterfaceReflectance.
//
// This package is for tests in a clone of this repository. Build the C library
// with cargo build --release -p ricemath-thinfilm-capi first. Then run
// go test -tags ricemath_capi ./cgo/... in go/. It does not work from the module cache.
package thinfilmcgo
