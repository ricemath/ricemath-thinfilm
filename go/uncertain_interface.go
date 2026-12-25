package thinfilm

import (
	"math"
	"math/cmplx"
)

// Interface functions with uncertainty, ported from src/uncertain/interface.rs.
// The plain function gives the nominal value; a complex forward-mode number in
// float64 gives the slopes of the real and imaginary parts.

// zd is a complex forward-mode number: each part is a real dual.
type zd struct{ re, im dual }

func zdConst(re, im float64, n int) zd { return zd{dualConst(re, n), dualConst(im, n)} }

func (a zd) add(o zd) zd { return zd{a.re.add(o.re), a.im.add(o.im)} }
func (a zd) sub(o zd) zd { return zd{a.re.sub(o.re), a.im.sub(o.im)} }
func (a zd) mul(o zd) zd {
	return zd{a.re.mul(o.re).sub(a.im.mul(o.im)), a.re.mul(o.im).add(a.im.mul(o.re))}
}

func (a zd) div(o zd) zd {
	d := o.re.mul(o.re).add(o.im.mul(o.im))
	return zd{
		a.re.mul(o.re).add(a.im.mul(o.im)).div(d),
		a.im.mul(o.re).sub(a.re.mul(o.im)).div(d),
	}
}
func (a zd) scaleBy(s dual) zd { return zd{a.re.mul(s), a.im.mul(s)} }
func (a zd) conj() zd          { return zd{a.re, a.im.scale(-1)} }

// exp returns e^a; the slope of e^a is e^a times the slope of a.
func (a zd) exp() zd {
	m := math.Exp(a.re.v)
	c, s := math.Cos(a.im.v), math.Sin(a.im.v)
	n := len(a.re.g)
	out := zd{dualConst(m*c, n), dualConst(m*s, n)}
	for k := 0; k < n; k++ {
		gr, gi := a.re.g[k], a.im.g[k]
		out.re.g[k] = m * (gr*c - gi*s)
		out.im.g[k] = m * (gr*s + gi*c)
	}
	return out
}

// qZ is the forward-wave root sqrt((n-xi)*(n+xi)) with its complex slopes.
// A zero numerator gives zero; a zero root gives NaN, as in the Rust code.
func qZ(n zd, xi dual) zd {
	nn := len(xi.g)
	nc := complex(n.re.v, n.im.v)
	q := cmplx.Sqrt((nc - complex(xi.v, 0)) * (nc + complex(xi.v, 0)))
	if imag(q) < 0 || (imag(q) == 0 && real(q) < 0) {
		q = -q
	}
	out := zdConst(real(q), imag(q), nn)
	for k := 0; k < nn; k++ {
		top := nc*complex(n.re.g[k], n.im.g[k]) - complex(xi.v*xi.g[k], 0)
		switch {
		case math.Abs(real(top))+math.Abs(imag(top)) <= 0:
		case cmplx.Abs(q) <= 0:
			out.re.g[k], out.im.g[k] = math.NaN(), math.NaN()
		default:
			d := top / q
			out.re.g[k], out.im.g[k] = real(d), imag(d)
		}
	}
	return out
}

type ifaceKind int

const (
	kindNormal ifaceKind = iota
	kindReflection
	kindTransmission
	kindReflectance
	kindRough
	kindDebye
	kindRoughT
	kindRoughR
)

func ifaceNames(kind ifaceKind, n int) []string {
	all := []string{"incident.re", "incident.im", "transmitted.re", "transmitted.im", "tangential_index", "wavelength", "roughness"}
	if kind == kindNormal {
		all = []string{"index.re", "index.im", "tangential_index"}
	}
	return all[:n]
}

// ifaceCoefficients returns r and t with slopes.
func ifaceCoefficients(p Polarization, ni, nt zd, qi, qt zd, n int) (r, t zd) {
	if p == PolarizationS {
		den := qi.add(qt)
		return qi.sub(qt).div(den), qi.mul(zd{dualConst(2, n), dualConst(0, n)}).div(den)
	}
	u, z := nt.mul(nt).mul(qi), ni.mul(ni).mul(qt)
	den := u.add(z)
	two := zd{dualConst(2, n), dualConst(0, n)}
	return u.sub(z).div(den), ni.mul(nt).mul(qi).mul(two).div(den)
}

// ifaceDual returns the output of one kind as a complex dual of the inputs vv.
func ifaceDual(kind ifaceKind, p Polarization, vv []float64) zd {
	n := len(vv)
	x := dualSeeds(vv)
	if kind == kindNormal {
		return qZ(zd{x[0], x[1]}, x[2])
	}
	ni, nt, xi := zd{x[0], x[1]}, zd{x[2], x[3]}, x[4]
	qi, qt := qZ(ni, xi), qZ(nt, xi)
	r, t := ifaceCoefficients(p, ni, nt, qi, qt, n)
	switch kind {
	case kindReflection:
		return r
	case kindTransmission:
		return t
	case kindReflectance:
		return zd{r.re.mul(r.re).add(r.im.mul(r.im)), dualConst(0, n)}
	case kindNormal, kindRough, kindRoughR, kindDebye, kindRoughT:
	}
	scale := dualConst(2*math.Pi, n).mul(x[6]).div(x[5])
	s2 := scale.mul(scale)
	var base, exponent zd
	switch kind {
	case kindRough, kindRoughR:
		base, exponent = r, qi.mul(qt).scaleBy(s2.scale(-2))
	case kindDebye:
		base, exponent = r, qi.mul(qi).scaleBy(s2.scale(-2))
	case kindRoughT:
		d := qi.sub(qt)
		base, exponent = t, d.mul(d).scaleBy(s2.scale(0.5))
	case kindNormal, kindReflection, kindTransmission, kindReflectance:
	}
	out := base.mul(exponent.exp())
	if kind == kindRoughR {
		return zd{out.re.mul(out.re).add(out.im.mul(out.im)), dualConst(0, n)}
	}
	return out
}

func ifaceNominal[T Float](kind ifaceKind, p Polarization, v []T) (Complex[T], error) {
	if kind == kindNormal {
		return NormalIndex(NewComplex(v[0], v[1]), v[2])
	}
	ni, nt := NewComplex(v[0], v[1]), NewComplex(v[2], v[3])
	switch kind {
	case kindNormal:
		return Complex[T]{}, nil
	case kindReflection:
		return FresnelReflection(p, ni, nt, v[4])
	case kindTransmission:
		return FresnelTransmission(p, ni, nt, v[4])
	case kindReflectance:
		x, err := InterfaceReflectance(p, ni, nt, v[4])
		return ComplexReal(x), err
	case kindRough:
		return RoughReflection(p, ni, nt, v[4], v[5], v[6])
	case kindDebye:
		return DebyeWallerReflection(p, ni, nt, v[4], v[5], v[6])
	case kindRoughT:
		return RoughTransmission(p, ni, nt, v[4], v[5], v[6])
	case kindRoughR:
		x, err := RoughInterfaceReflectance(p, ni, nt, v[4], v[5], v[6])
		return ComplexReal(x), err
	}
	return Complex[T]{}, nil
}

// ifaceInputCount is the number of inputs of one kind.
func ifaceInputCount(kind ifaceKind) int {
	switch kind {
	case kindNormal:
		return 3
	case kindReflection, kindTransmission, kindReflectance:
		return 5
	case kindRough, kindDebye, kindRoughT, kindRoughR:
		return 7
	}
	return 7
}

// ComplexResult holds the propagated real and imaginary parts of a complex
// output. A part that has no finite slope is unavailable on its own.
type ComplexResult[T Float] struct{ Re, Im Result[T] }

func ifaceRun[T Float](kind ifaceKind, p Polarization, v, u []T, r [][]T, full bool) (ComplexResult[T], error) {
	n := len(v)
	want := ifaceInputCount(kind)
	if n != want || len(u) != want {
		return ComplexResult[T]{}, &InvalidInputError{Name: "values", Reason: "length differs from the input count"}
	}
	nominal, err := ifaceNominal(kind, p, v)
	if err != nil {
		return ComplexResult[T]{}, err
	}
	names := ifaceNames(kind, n)
	l, err := factorU(u, r, names)
	if err != nil {
		return ComplexResult[T]{}, err
	}
	xiPos := 4
	if kind == kindNormal {
		xiPos = 2
	}
	gapGradient := func(npos int) []float64 {
		g := make([]float64, n)
		g[npos], g[xiPos] = 1, -1
		return g
	}
	pairs := [][3]int{{0, 1, 0}, {2, 3, 1}}
	if kind == kindNormal {
		pairs = pairs[:1]
	}
	for _, pr := range pairs {
		if reason := directionReason(v, u, l, pr, xiPos, gapGradient(pr[0])); reason != "" {
			return ComplexResult[T]{}, &UnavailableError{Reason: reason}
		}
	}
	w := limits(v, u, names, -1)
	hasU := anyU(u)
	for _, pr := range pairs {
		if float64(v[pr[1]]) <= 2*float64(u[pr[1]]) &&
			math.Abs(float64(v[pr[0]])-float64(v[xiPos])) <= 2*deviation64(gapGradient(pr[0]), u, l) && hasU && w == nil {
			name := "index/tangential_index"
			if pr[2] == 1 {
				name = "transmitted/tangential_index"
			}
			w = &Warning{Kind: WarningNearLimit, Input: name}
		}
	}
	z := ifaceDual(kind, p, toF64(v))
	re, errRe := outputF64(T(nominal.Re), z.re.g, u, l, w, full, names)
	im, errIm := outputF64(T(nominal.Im), z.im.g, u, l, w, full, names)
	if errRe != nil && errIm != nil {
		return ComplexResult[T]{}, &UnavailableError{Reason: "index/tangential_index has no finite single derivative"}
	}
	return ComplexResult[T]{Re: failedPart(re, errRe), Im: failedPart(im, errIm)}, nil
}

// failedPart marks one part of a complex result as unavailable when it has an error.
func failedPart[T Float](res Result[T], e error) Result[T] {
	if e != nil {
		res = unavailableResult[T](e.Error())
		res.Err = e
	}
	return res
}

func ifaceReal[T Float](kind ifaceKind, p Polarization, v, u []T, r [][]T, full bool) (Result[T], error) {
	c, err := ifaceRun(kind, p, v, u, r, full)
	if err != nil {
		return Result[T]{}, err
	}
	if c.Re.Err != nil {
		return Result[T]{}, c.Re.Err
	}
	return c.Re, nil
}

func ifaceU[T Float](kind ifaceKind, p Polarization, m ...Measured[T]) (ComplexResult[T], error) {
	v, u := measuredSplit(m...)
	return ifaceRun(kind, p, v, u, nil, false)
}

// NormalIndexU propagates measured inputs through NormalIndex.
func NormalIndexU[T Float](indexRe, indexIm, tangentialIndex Measured[T]) (ComplexResult[T], error) {
	return ifaceU(kindNormal, PolarizationS, indexRe, indexIm, tangentialIndex)
}

// NormalIndexPropagate takes values [index.re, index.im, tangentialIndex].
func NormalIndexPropagate[T Float](values, stdDev []T, correlation [][]T) (ComplexResult[T], error) {
	return ifaceRun(kindNormal, PolarizationS, values, stdDev, correlation, true)
}

// FresnelReflectionU propagates measured inputs through FresnelReflection.
func FresnelReflectionU[T Float](polarization Polarization, incidentRe, incidentIm, transmittedRe, transmittedIm, tangentialIndex Measured[T]) (ComplexResult[T], error) {
	return ifaceU(kindReflection, polarization, incidentRe, incidentIm, transmittedRe, transmittedIm, tangentialIndex)
}

// FresnelReflectionPropagate takes values [incident.re, incident.im, transmitted.re, transmitted.im, tangentialIndex].
func FresnelReflectionPropagate[T Float](polarization Polarization, values, stdDev []T, correlation [][]T) (ComplexResult[T], error) {
	return ifaceRun(kindReflection, polarization, values, stdDev, correlation, true)
}

// FresnelTransmissionU propagates measured inputs through FresnelTransmission.
func FresnelTransmissionU[T Float](polarization Polarization, incidentRe, incidentIm, transmittedRe, transmittedIm, tangentialIndex Measured[T]) (ComplexResult[T], error) {
	return ifaceU(kindTransmission, polarization, incidentRe, incidentIm, transmittedRe, transmittedIm, tangentialIndex)
}

// FresnelTransmissionPropagate takes the values of FresnelReflectionPropagate.
func FresnelTransmissionPropagate[T Float](polarization Polarization, values, stdDev []T, correlation [][]T) (ComplexResult[T], error) {
	return ifaceRun(kindTransmission, polarization, values, stdDev, correlation, true)
}

// InterfaceReflectanceU propagates measured inputs through InterfaceReflectance.
func InterfaceReflectanceU[T Float](polarization Polarization, incidentRe, incidentIm, transmittedRe, transmittedIm, tangentialIndex Measured[T]) (Result[T], error) {
	v, u := measuredSplit(incidentRe, incidentIm, transmittedRe, transmittedIm, tangentialIndex)
	return ifaceReal(kindReflectance, polarization, v, u, nil, false)
}

// InterfaceReflectancePropagate takes the values of FresnelReflectionPropagate.
func InterfaceReflectancePropagate[T Float](polarization Polarization, values, stdDev []T, correlation [][]T) (Result[T], error) {
	return ifaceReal(kindReflectance, polarization, values, stdDev, correlation, true)
}

func roughU[T Float](kind ifaceKind, p Polarization, m []Measured[T]) (ComplexResult[T], error) {
	v, u := measuredSplit(m...)
	return ifaceRun(kind, p, v, u, nil, false)
}

// RoughReflectionU propagates measured inputs through RoughReflection.
func RoughReflectionU[T Float](polarization Polarization, incidentRe, incidentIm, transmittedRe, transmittedIm, tangentialIndex, wavelength, roughness Measured[T]) (ComplexResult[T], error) {
	return roughU(kindRough, polarization, []Measured[T]{incidentRe, incidentIm, transmittedRe, transmittedIm, tangentialIndex, wavelength, roughness})
}

// RoughReflectionPropagate takes values [incident.re, incident.im, transmitted.re, transmitted.im, tangentialIndex, wavelength, roughness].
func RoughReflectionPropagate[T Float](polarization Polarization, values, stdDev []T, correlation [][]T) (ComplexResult[T], error) {
	return ifaceRun(kindRough, polarization, values, stdDev, correlation, true)
}

// DebyeWallerReflectionU propagates measured inputs through DebyeWallerReflection.
func DebyeWallerReflectionU[T Float](polarization Polarization, incidentRe, incidentIm, transmittedRe, transmittedIm, tangentialIndex, wavelength, roughness Measured[T]) (ComplexResult[T], error) {
	return roughU(kindDebye, polarization, []Measured[T]{incidentRe, incidentIm, transmittedRe, transmittedIm, tangentialIndex, wavelength, roughness})
}

// DebyeWallerReflectionPropagate takes the values of RoughReflectionPropagate.
func DebyeWallerReflectionPropagate[T Float](polarization Polarization, values, stdDev []T, correlation [][]T) (ComplexResult[T], error) {
	return ifaceRun(kindDebye, polarization, values, stdDev, correlation, true)
}

// RoughTransmissionU propagates measured inputs through RoughTransmission.
func RoughTransmissionU[T Float](polarization Polarization, incidentRe, incidentIm, transmittedRe, transmittedIm, tangentialIndex, wavelength, roughness Measured[T]) (ComplexResult[T], error) {
	return roughU(kindRoughT, polarization, []Measured[T]{incidentRe, incidentIm, transmittedRe, transmittedIm, tangentialIndex, wavelength, roughness})
}

// RoughTransmissionPropagate takes the values of RoughReflectionPropagate.
func RoughTransmissionPropagate[T Float](polarization Polarization, values, stdDev []T, correlation [][]T) (ComplexResult[T], error) {
	return ifaceRun(kindRoughT, polarization, values, stdDev, correlation, true)
}

// RoughInterfaceReflectanceU propagates measured inputs through RoughInterfaceReflectance.
func RoughInterfaceReflectanceU[T Float](polarization Polarization, incidentRe, incidentIm, transmittedRe, transmittedIm, tangentialIndex, wavelength, roughness Measured[T]) (Result[T], error) {
	v, u := measuredSplit(incidentRe, incidentIm, transmittedRe, transmittedIm, tangentialIndex, wavelength, roughness)
	return ifaceReal(kindRoughR, polarization, v, u, nil, false)
}

// RoughInterfaceReflectancePropagate takes the values of RoughReflectionPropagate.
func RoughInterfaceReflectancePropagate[T Float](polarization Polarization, values, stdDev []T, correlation [][]T) (Result[T], error) {
	return ifaceReal(kindRoughR, polarization, values, stdDev, correlation, true)
}

// directionReason gives the reason when a pair of inputs has a direction-dependent derivative.
func directionReason[T Float](v, u []T, l [][]float64, pr [3]int, xiPos int, grad []float64) string {
	if float64(v[xiPos]) <= 0 && u[xiPos] <= 0 {
		return ""
	}
	gapSD := deviation64(grad, u, l)
	kSD := float64(u[pr[1]])
	if (gapSD > 0 || kSD > 0) && math.Abs(float64(v[pr[0]])-float64(v[xiPos])) <= 2*gapSD && float64(v[pr[1]]) <= 2*kSD {
		if pr[2] == 1 {
			return "transmitted and tangential_index have a direction-dependent derivative"
		}
		return "incident/index and tangential_index have a direction-dependent derivative"
	}
	return ""
}
