package thinfilm

// Complex represents Re + i Im, with units supplied by the caller; it does not validate inputs.
type Complex[T Float] struct {
	Re T // Re is the real component, in caller units.
	Im T // Im is the imaginary component, in caller units.
}

// NewComplex returns re + i im in caller units, without validation or errors.
func NewComplex[T Float](re, im T) Complex[T] { return Complex[T]{Re: re, Im: im} }

// ComplexReal returns re + i 0 in caller units, without validation or errors.
func ComplexReal[T Float](re T) Complex[T] { return NewComplex(re, T(0)) }

// Conj returns Re - i Im in the same units, without errors.
func (z Complex[T]) Conj() Complex[T] { return NewComplex(z.Re, -z.Im) }

// NormSqr returns Re² + Im² in squared input units; overflow yields infinity, not an error.
func (z Complex[T]) NormSqr() T { return T(z.Re*z.Re) + T(z.Im*z.Im) }

// Abs returns hypot(Re, Im) in input units, without errors.
func (z Complex[T]) Abs() T { return hypot(z.Re, z.Im) }

// Scale returns (Re*s, Im*s), with units multiplied by those of s, without errors.
func (z Complex[T]) Scale(s T) Complex[T] { return NewComplex(z.Re*s, z.Im*s) }

// Sqrt returns the principal square root in square-root input units, without
// errors. Its imaginary sign follows Im, including negative zero.
func (z Complex[T]) Sqrt() Complex[T] {
	x, y := z.Re, z.Im
	if x == 0 && y == 0 {
		return NewComplex(T(0), y)
	}
	m := hypot(x, y)
	if x >= 0 {
		t := sqrt((m + x) * fromF64[T](0.5))
		return NewComplex(t, y/(t*2))
	}
	t := sqrt((m - x) * fromF64[T](0.5))
	im := t
	if isSignNegative(y) {
		im = -t
	}
	return NewComplex(abs(y)/(t*2), im)
}

// Cis returns exp(i*z) = exp(-Im)*(cos(Re)+i*sin(Re)), dimensionless for
// a phase in radians; overflow or invalid inputs yield nonfinite values, not errors.
func (z Complex[T]) Cis() Complex[T] {
	e := exp(-z.Im)
	return NewComplex(e*cos(z.Re), e*sin(z.Re))
}

// IsFinite reports whether both components are finite, independent of units; no errors.
func (z Complex[T]) IsFinite() bool { return isFinite(z.Re) && isFinite(z.Im) }

// Add returns z+w in their shared units, without errors.
func (z Complex[T]) Add(w Complex[T]) Complex[T] { return NewComplex(z.Re+w.Re, z.Im+w.Im) }

// Sub returns z-w in their shared units, without errors.
func (z Complex[T]) Sub(w Complex[T]) Complex[T] { return NewComplex(z.Re-w.Re, z.Im-w.Im) }

// Mul returns (ac-bd)+i(ad+bc), with multiplied units, without errors.
func (z Complex[T]) Mul(w Complex[T]) Complex[T] {
	return NewComplex(T(z.Re*w.Re)-T(z.Im*w.Im), T(z.Re*w.Im)+T(z.Im*w.Re))
}

// Div returns z/w using Smith division, with divided units; a zero divisor
// produces nonfinite components rather than an error.
func (z Complex[T]) Div(w Complex[T]) Complex[T] {
	a, b, c, d := z.Re, z.Im, w.Re, w.Im
	if abs(c) >= abs(d) {
		r := d / c
		den := c + T(d*r)
		return NewComplex((a+T(b*r))/den, (b-T(a*r))/den)
	}
	r := c / d
	den := T(c*r) + d
	return NewComplex((T(a*r)+b)/den, (T(b*r)-a)/den)
}

// Neg returns -Re-i*Im in input units, without errors.
func (z Complex[T]) Neg() Complex[T] { return NewComplex(-z.Re, -z.Im) }
