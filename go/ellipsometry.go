package thinfilm

import "math"

func checkCoefficient[T Float](name string, z Complex[T]) error {
	if e := checkFinite(name, z.Re); e != nil {
		return e
	}
	return checkFinite(name, z.Im)
}

func checkEllipsometryAngle[T Float](angle T) error {
	if e := checkFinite("angle", angle); e != nil {
		return e
	}
	if angle <= 0 || angle >= T(math.Pi)*T(.5) {
		return &InvalidInputError{Name: "angle", Reason: "must be greater than 0 and less than pi/2"}
	}
	return nil
}

func checkEllipsometricAngles[T Float](psi, delta T) error {
	if e := checkFinite("psi", psi); e != nil {
		return e
	}
	if psi < 0 || psi >= T(math.Pi)*T(.5) {
		return &InvalidInputError{Name: "psi", Reason: "must be in [0, pi/2)"}
	}
	return checkFinite("delta", delta)
}

// EllipsometricAngles returns [atan2(|rp|,|rs|), arg(rp/rs)] in radians.
// InvalidInputError names r_p or r_s with nonfinite parts; NoValueError means
// a zero coefficient or a nonfinite result. Coefficients are dimensionless.
func EllipsometricAngles[T Float](rp, rs Complex[T]) ([2]T, error) {
	if e := checkCoefficient("r_p", rp); e != nil {
		return [2]T{}, e
	}
	if e := checkCoefficient("r_s", rs); e != nil {
		return [2]T{}, e
	}
	mp, ms := hypot(rp.Re, rp.Im), hypot(rs.Re, rs.Im)
	if mp == 0 || ms == 0 {
		return [2]T{}, &NoValueError{Reason: "a reflection coefficient is 0"}
	}
	psi := atan2(mp, ms)
	up, us := NewComplex(rp.Re/mp, rp.Im/mp), NewComplex(rs.Re/ms, rs.Im/ms)
	w := up.Mul(us.Conj())
	return checkedPair([2]T{psi, atan2(w.Im, w.Re)})
}

// PseudoDielectric returns ambient²*sin²(angle)*(1+tan²(angle)*((1-rho)/(1+rho))²),
// where rho=rp/rs. The result and indices are dimensionless; angle is in radians.
// InvalidInputError names nonfinite coefficients, nonpositive ambient, or angle
// outside (0,pi/2). NoValueError means rs=0, rho=-1, or a nonfinite result.
func PseudoDielectric[T Float](rp, rs Complex[T], ambient, angle T) (Complex[T], error) {
	if e := checkCoefficient("r_p", rp); e != nil {
		return Complex[T]{}, e
	}
	if e := checkCoefficient("r_s", rs); e != nil {
		return Complex[T]{}, e
	}
	if e := checkPositive("ambient", ambient); e != nil {
		return Complex[T]{}, e
	}
	if e := checkEllipsometryAngle(angle); e != nil {
		return Complex[T]{}, e
	}
	one := ComplexReal(T(1))
	rho := rp.Div(rs)
	g := one.Sub(rho).Div(one.Add(rho))
	s, c := sin(angle), cos(angle)
	st, tangent := T(s*ambient), s/c
	return checkedComplex(one.Add(g.Mul(g).Scale(tangent * tangent)).Scale(st * st))
}

// StackEllipsometricAngles returns [psi,delta] from the P/S stack reflection
// ratio tan(psi)*exp(i*delta), in radians. Thickness and wavelength share caller
// units; indices are dimensionless. InvalidInputError and NoValueError propagate
// from StackReflection (P then S) and EllipsometricAngles, in that order.
func StackEllipsometricAngles[T Float](ambient T, layers []Layer[T], substrate Complex[T], wavelength, angle T) ([2]T, error) {
	rp, e := StackReflection(PolarizationP, ambient, layers, substrate, wavelength, angle)
	if e != nil {
		return [2]T{}, e
	}
	rs, e := StackReflection(PolarizationS, ambient, layers, substrate, wavelength, angle)
	if e != nil {
		return [2]T{}, e
	}
	return EllipsometricAngles(rp, rs)
}

// RhoFromAngles returns dimensionless tan(psi)*exp(i*delta) for angles in radians.
// InvalidInputError names psi outside finite [0,pi/2) or nonfinite delta;
// NoValueError means a nonfinite result.
func RhoFromAngles[T Float](psi, delta T) (Complex[T], error) {
	if e := checkEllipsometricAngles(psi, delta); e != nil {
		return Complex[T]{}, e
	}
	tangent := sin(psi) / cos(psi)
	return checkedComplex(NewComplex(tangent*cos(delta), tangent*sin(delta)))
}

// EllipsometricNsc returns dimensionless [cos(2*psi),sin(2*psi)*cos(delta),
// sin(2*psi)*sin(delta)] for radian angles. InvalidInputError names psi outside
// finite [0,pi/2) or nonfinite delta. Some instruments reverse the sign of S.
func EllipsometricNsc[T Float](psi, delta T) ([3]T, error) {
	if e := checkEllipsometricAngles(psi, delta); e != nil {
		return [3]T{}, e
	}
	twice := T(2) * psi
	sine := sin(twice)
	return [3]T{cos(twice), sine * cos(delta), sine * sin(delta)}, nil
}

// PseudoDielectricFromAngles returns PseudoDielectric(tan(psi)*exp(i*delta),1,
// ambient,angle), dimensionless for radian angles and a dimensionless ambient.
// InvalidInputError and NoValueError propagate from RhoFromAngles then
// PseudoDielectric, preserving argument validation order.
func PseudoDielectricFromAngles[T Float](psi, delta, ambient, angle T) (Complex[T], error) {
	rho, e := RhoFromAngles(psi, delta)
	if e != nil {
		return Complex[T]{}, e
	}
	return PseudoDielectric(rho, ComplexReal(T(1)), ambient, angle)
}
