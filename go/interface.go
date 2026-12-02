package thinfilm

import "math"

// firstError preserves argument precedence for independent, side-effect-free checks.
func firstError(checks ...error) error {
	for _, e := range checks {
		if e != nil {
			return e
		}
	}
	return nil
}

func checkedComplex[T Float](z Complex[T], inputError ...error) (Complex[T], error) {
	if e := firstError(inputError...); e != nil {
		return Complex[T]{}, e
	}
	if !z.IsFinite() {
		return Complex[T]{}, &NoValueError{Reason: "the result is not finite"}
	}
	return z, nil
}

func qOf[T Float](n Complex[T], xi T) Complex[T] {
	q := NewComplex(n.Re-xi, n.Im).Mul(NewComplex(n.Re+xi, n.Im)).Sqrt()
	if q.Im < 0 || (q.Im == 0 && q.Re < 0) {
		return q.Neg()
	}
	return q
}

func coefficients[T Float](p Polarization, ni, nt Complex[T], xi T) (Complex[T], Complex[T]) {
	qi, qt := qOf(ni, xi), qOf(nt, xi)
	if p == PolarizationS {
		den := qi.Add(qt)
		return qi.Sub(qt).Div(den), qi.Scale(2).Div(den)
	}
	u, v := nt.Mul(nt).Mul(qi), ni.Mul(ni).Mul(qt)
	den := u.Add(v)
	return u.Sub(v).Div(den), ni.Mul(nt).Mul(qi).Scale(2).Div(den)
}

func flux[T Float](p Polarization, n, q Complex[T]) T {
	if p == PolarizationS {
		return q.Re
	}
	return n.Mul(q.Conj()).Div(n.Conj()).Re
}

func powerTransmittance[T Float](p Polarization, t, ni, nt Complex[T], xi T, inputError ...error) (T, error) {
	if e := firstError(inputError...); e != nil {
		return 0, e
	}
	fi := flux(p, ni, qOf(ni, xi))
	if fi > 0 {
		return checkedValue(t.NormSqr() * (flux(p, nt, qOf(nt, xi)) / fi))
	}
	return 0, &NoValueError{Reason: "no energy flux in the incident medium"}
}

func checkInterface[T Float](incident, transmitted Complex[T], xi T) error {
	return firstError(checkIndex("incident", incident), checkIndex("transmitted", transmitted), checkNonNegative("tangential_index", xi))
}

func interfaceAmplitudes[T Float](p Polarization, ni, nt Complex[T], xi T) (Complex[T], Complex[T], error) {
	if e := checkInterface(ni, nt, xi); e != nil {
		return Complex[T]{}, Complex[T]{}, e
	}
	r, t := coefficients(p, ni, nt, xi)
	return r, t, nil
}

func reflectedPower[T Float](r Complex[T], e error) (T, error) {
	if e != nil {
		return 0, e
	}
	return checkedValue(r.NormSqr())
}

// NormalIndex returns sqrt((index-xi)*(index+xi)), dimensionless, on the forward-wave branch.
// InvalidInputError names index or tangential_index; NoValueError means nonfinite output.
func NormalIndex[T Float](index Complex[T], tangentialIndex T) (Complex[T], error) {
	if e := firstError(checkIndex("index", index), checkNonNegative("tangential_index", tangentialIndex)); e != nil {
		return Complex[T]{}, e
	}
	return checkedComplex(qOf(index, tangentialIndex))
}

// FresnelReflection returns dimensionless r_s=(qi-qt)/(qi+qt) or r_p=(Nt²*qi-Ni²*qt)/(Nt²*qi+Ni²*qt). Indices and xi are dimensionless.
// InvalidInputError names incident, transmitted, or tangential_index; NoValueError means nonfinite output.
func FresnelReflection[T Float](polarization Polarization, incident, transmitted Complex[T], tangentialIndex T) (Complex[T], error) {
	r, _, e := interfaceAmplitudes(polarization, incident, transmitted, tangentialIndex)
	return checkedComplex(r, e)
}

// FresnelTransmission returns dimensionless t_s=2*qi/(qi+qt) or t_p=2*Ni*Nt*qi/(Nt²*qi+Ni²*qt). Indices and xi are dimensionless.
// InvalidInputError names incident, transmitted, or tangential_index; NoValueError means nonfinite output.
func FresnelTransmission[T Float](polarization Polarization, incident, transmitted Complex[T], tangentialIndex T) (Complex[T], error) {
	_, t, e := interfaceAmplitudes(polarization, incident, transmitted, tangentialIndex)
	return checkedComplex(t, e)
}

// InterfaceReflectance returns |r|², dimensionless, for dimensionless indices and xi.
// InvalidInputError names incident, transmitted, or tangential_index; NoValueError means nonfinite output.
func InterfaceReflectance[T Float](polarization Polarization, incident, transmitted Complex[T], tangentialIndex T) (T, error) {
	r, _, e := interfaceAmplitudes(polarization, incident, transmitted, tangentialIndex)
	return reflectedPower(r, e)
}

// InterfaceTransmittance returns |t|²*ft/fi, dimensionless, with f=Re(q) for s and Re(N*conj(q)/conj(N)) for p. Indices and xi are dimensionless.
// InvalidInputError names incident, transmitted, or tangential_index; NoValueError means no incident energy flux or nonfinite output.
func InterfaceTransmittance[T Float](polarization Polarization, incident, transmitted Complex[T], tangentialIndex T) (T, error) {
	_, t, e := interfaceAmplitudes(polarization, incident, transmitted, tangentialIndex)
	return powerTransmittance(polarization, t, incident, transmitted, tangentialIndex, e)
}

func roughAmplitude[T Float](p Polarization, ni, nt Complex[T], xi, wavelength, roughness T, kind uint8) (Complex[T], error) {
	if e := firstError(checkInterface(ni, nt, xi), checkPositive("wavelength", wavelength), checkNonNegative("roughness", roughness)); e != nil {
		return Complex[T]{}, e
	}
	r, t := coefficients(p, ni, nt, xi)
	base := r
	if kind == 2 {
		base = t
	}
	if roughness == 0 {
		return checkedComplex(base)
	}
	factor := T(2) * T(math.Pi) / wavelength
	k1, k2 := qOf(ni, xi).Scale(factor), qOf(nt, xi).Scale(factor)
	var exponent Complex[T]
	switch kind {
	case 0:
		exponent = k1.Mul(k2).Scale(-T(2) * (roughness * roughness))
	case 1:
		exponent = k1.Mul(k1).Scale(-T(2) * (roughness * roughness))
	default:
		exponent = k1.Sub(k2).Mul(k1.Sub(k2)).Scale((roughness * roughness) * T(.5))
	}
	return checkedComplex(base.Mul(NewComplex(exponent.Im, -exponent.Re).Cis()))
}

// RoughReflection returns dimensionless r*exp(-2*k1*k2*roughness²), k=2*pi*q/wavelength. Wavelength and roughness share a length unit; indices and xi are dimensionless.
// InvalidInputError names the first invalid medium, xi, wavelength, or roughness; NoValueError means nonfinite output. Medium and xi names match FresnelReflection.
func RoughReflection[T Float](polarization Polarization, incident, transmitted Complex[T], tangentialIndex, wavelength, roughness T) (Complex[T], error) {
	return roughAmplitude(polarization, incident, transmitted, tangentialIndex, wavelength, roughness, 0)
}

// DebyeWallerReflection returns dimensionless r*exp(-2*k1²*roughness²), k1=2*pi*qi/wavelength. Wavelength and roughness share a length unit; indices and xi are dimensionless.
// InvalidInputError names invalid media, tangential_index, wavelength, or roughness; NoValueError means nonfinite output.
func DebyeWallerReflection[T Float](polarization Polarization, incident, transmitted Complex[T], tangentialIndex, wavelength, roughness T) (Complex[T], error) {
	return roughAmplitude(polarization, incident, transmitted, tangentialIndex, wavelength, roughness, 1)
}

// RoughTransmission returns dimensionless t*exp((k1-k2)²*roughness²/2), k=2*pi*q/wavelength. Wavelength and roughness share a length unit; indices and xi are dimensionless.
// InvalidInputError names invalid media, tangential_index, wavelength, or roughness; NoValueError means nonfinite output.
func RoughTransmission[T Float](polarization Polarization, incident, transmitted Complex[T], tangentialIndex, wavelength, roughness T) (Complex[T], error) {
	return roughAmplitude(polarization, incident, transmitted, tangentialIndex, wavelength, roughness, 2)
}

// RoughInterfaceReflectance returns |RoughReflection|², dimensionless. Wavelength and roughness share a length unit; indices and xi are dimensionless.
// InvalidInputError names invalid media, tangential_index, wavelength, or roughness; NoValueError means nonfinite amplitude or power.
func RoughInterfaceReflectance[T Float](polarization Polarization, incident, transmitted Complex[T], tangentialIndex, wavelength, roughness T) (T, error) {
	r, e := roughAmplitude(polarization, incident, transmitted, tangentialIndex, wavelength, roughness, 0)
	return reflectedPower(r, e)
}
