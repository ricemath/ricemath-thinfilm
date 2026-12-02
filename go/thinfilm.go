// Package thinfilm provides thin-film optics for float32 and float64.
// It ports this repository's Rust crate ricemath-thinfilm.
// Thickness and wavelength share a caller-chosen length unit; angles are
// in radians and refractive indices are dimensionless.
package thinfilm

// Version is the library version, shared with the Rust crate.
const Version = "0.1.0"

// Float is the set of supported floating-point types.
type Float interface {
	~float32 | ~float64
}
