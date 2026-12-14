package thinfilm

// Version is the library version, shared with the Rust crate.
const Version = "0.1.1"

// Float is the set of supported floating-point types.
type Float interface {
	~float32 | ~float64
}
