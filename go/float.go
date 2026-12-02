package thinfilm

import "math"

// abs and the flags are exact, as in Rust libm; sqrt is correctly rounded
// for float64 and float32. Other math wrappers use Go algorithms rather than
// libm, computing float32 inputs in float64 before conversion. Agreement with
// Rust is within fixture tolerances, rather than a promise of identical bits.
func is32[T Float]() bool { return T(16777217) == T(16777216) }

func epsilon[T Float]() T {
	if is32[T]() {
		return fromF64[T](0x1p-23)
	}
	return fromF64[T](0x1p-52)
}
func fromF64[T Float](v float64) T { return T(v) }
func fmin[T Float](a, b T) T {
	if a < b {
		return a
	}
	return b
}

func fmax[T Float](a, b T) T {
	if a > b {
		return a
	}
	return b
}
func isFinite[T Float](x T) bool       { return !isNaN(x) && !math.IsInf(float64(x), 0) }
func isNaN[T Float](x T) bool          { return math.IsNaN(float64(x)) }
func isSignNegative[T Float](x T) bool { return math.Signbit(float64(x)) }
func abs[T Float](x T) T               { return T(math.Abs(float64(x))) }
func sqrt[T Float](x T) T              { return T(math.Sqrt(float64(x))) }
func cbrt[T Float](x T) T              { return T(math.Cbrt(float64(x))) }
func exp[T Float](x T) T               { return T(math.Exp(float64(x))) }
func ln[T Float](x T) T                { return T(math.Log(float64(x))) }
func sin[T Float](x T) T               { return T(math.Sin(float64(x))) }
func cos[T Float](x T) T               { return T(math.Cos(float64(x))) }
func tanh[T Float](x T) T              { return T(math.Tanh(float64(x))) }
func asin[T Float](x T) T              { return T(math.Asin(float64(x))) }
func atan2[T Float](x, y T) T          { return T(math.Atan2(float64(x), float64(y))) }
func hypot[T Float](x, y T) T          { return T(math.Hypot(float64(x), float64(y))) }
func checkFinite[T Float](name string, v T) error {
	if !isFinite(v) {
		return &InvalidInputError{Name: name, Reason: "must be finite"}
	}
	return nil
}

func checkNonNegative[T Float](name string, v T) error {
	if err := checkFinite(name, v); err != nil {
		return err
	}
	if v < 0 {
		return &InvalidInputError{Name: name, Reason: "must be at least 0"}
	}
	return nil
}

func checkPositive[T Float](name string, v T) error {
	if err := checkFinite(name, v); err != nil {
		return err
	}
	if v <= 0 {
		return &InvalidInputError{Name: name, Reason: "must be greater than 0"}
	}
	return nil
}

func checkIndex[T Float](name string, v Complex[T]) error {
	if err := checkPositive(name, v.Re); err != nil {
		return err
	}
	return checkNonNegative(name, v.Im)
}
