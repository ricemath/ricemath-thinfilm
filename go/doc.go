// Package thinfilm provides thin-film optics for float32 and float64.
// It ports this repository's Rust crate ricemath-thinfilm.
// It calculates interface and film reflection, coherent and incoherent stacks,
// ellipsometric angles, refraction, colour, and quarter-wave coating designs.
// It is pure Go and uses only the standard library. It does not need cgo.
// Thickness and wavelength share a caller-chosen length unit. Angles are in
// radians. Refractive indices are dimensionless.
//
// # Types
//
// The [Float] type set accepts ~float32 and ~float64, including defined types
// with these underlying types. [Complex] holds real and imaginary components.
// [Layer] holds a complex index and a thickness. [Polarization] selects s or p.
//
// # Errors
//
// Optical functions return an error as their last result. A nil error means
// success. Check the error before using the result. Use errors.Is with
// [ErrInvalidInput] or [ErrNoValue] to classify an error. Use errors.As with
// [InvalidInputError] or [NoValueError] to read its details.
//
// # Examples
//
// See the examples for [BrewsterAngle], [NormalIndex], [InternalTransmittance],
// and [StackReflection]. The package examples also show error handling.
package thinfilm
