package thinfilm

import "math"

// Film amplitudes, phase thickness and slab powers with uncertainty, ported
// from src/uncertain/film.rs. The plain function gives the nominal value.

func qF(n zd, xi dual) zd {
	re, im := qDual(n.re, n.im, xi)
	return zd{re, im}
}

func zdReal(a dual) zd { return zd{a, dualConst(0, len(a.g))} }

func coeffsF(p Polarization, ni, nt zd, xi dual) (r, t zd) {
	n := len(xi.g)
	qi, qt := qF(ni, xi), qF(nt, xi)
	two := zdReal(dualConst(2, n))
	if p == PolarizationS {
		den := qi.add(qt)
		return qi.sub(qt).div(den), qi.mul(two).div(den)
	}
	u, w := nt.mul(nt).mul(qi), ni.mul(ni).mul(qt)
	den := u.add(w)
	return u.sub(w).div(den), ni.mul(nt).mul(qi).mul(two).div(den)
}

func fluxF(p Polarization, n, q zd) dual {
	if p == PolarizationS {
		return q.re
	}
	return n.mul(q.conj()).div(n.conj()).re
}

func normSqrF(z zd) dual { return z.re.mul(z.re).add(z.im.mul(z.im)) }

func powerF(p Polarization, t, ni, nt zd, xi dual) dual {
	return normSqrF(t).mul(fluxF(p, nt, qF(nt, xi)).div(fluxF(p, ni, qF(ni, xi))))
}

// airyF returns the film amplitudes (r, t) from x = ambient, film.re, film.im, thickness, ..., wavelength, angle.
func airyF(p Polarization, x []dual, sub zd) (r, t zd) {
	n := len(x[0].g)
	ambient, film, d := x[0], zd{x[1], x[2]}, x[3]
	wl, angle := x[len(x)-2], x[len(x)-1]
	xi := ambient.mul(angle.sin())
	n0 := zdReal(ambient)
	r01, t01 := coeffsF(p, n0, film, xi)
	r12, t12 := coeffsF(p, film, sub, xi)
	beta := qF(film, xi).scaleBy(dualConst(2*math.Pi, n).mul(d.div(wl)))
	e1 := zd{beta.im.scale(-1), beta.re}.exp()
	x2 := r12.mul(e1.mul(e1))
	den := zdReal(dualConst(1, n)).add(r01.mul(x2))
	return r01.add(x2).div(den), t01.mul(t12).mul(e1).div(den)
}

var filmNames = []string{"ambient", "film.index.re", "film.index.im", "film.thickness", "substrate.re", "substrate.im", "wavelength", "angle"}

// complexOut builds the two parts of a complex output; a part with no finite
// slope is unavailable alone, and both unavailable is an error.
func complexOut[T Float](nominal Complex[T], z zd, u []T, l [][]float64, w *Warning, full bool, names []string) (ComplexResult[T], error) {
	res, err := partsOf([]T{nominal.Re, nominal.Im}, []dual{z.re, z.im}, u, l, w, full, names)
	if err != nil {
		return ComplexResult[T]{}, err
	}
	return ComplexResult[T]{Re: res[0], Im: res[1]}, nil
}

func filmRun[T Float](transmission bool, p Polarization, v, u []T, r [][]T) (ComplexResult[T], error) {
	if len(v) != 8 || len(u) != 8 {
		return ComplexResult[T]{}, &InvalidInputError{Name: "values", Reason: "length differs from the input count"}
	}
	film, sub := Layer[T]{Index: NewComplex(v[1], v[2]), Thickness: v[3]}, NewComplex(v[4], v[5])
	var nominal Complex[T]
	var err error
	if transmission {
		nominal, err = FilmTransmission(p, v[0], film, sub, v[6], v[7])
	} else {
		nominal, err = FilmReflection(p, v[0], film, sub, v[6], v[7])
	}
	if err != nil {
		return ComplexResult[T]{}, err
	}
	l, err := factorU(u, r, filmNames)
	if err != nil {
		return ComplexResult[T]{}, err
	}
	x := dualSeeds(v)
	rr, tt := airyF(p, x, zd{x[4], x[5]})
	out := rr
	if transmission {
		out = tt
	}
	return complexOut(nominal, out, u, l, limits(v, u, filmNames, 7), true, filmNames)
}

func filmU[T Float](transmission bool, p Polarization, m ...Measured[T]) (ComplexResult[T], error) {
	v, u := measuredSplit(m...)
	return filmRun(transmission, p, v, u, nil)
}

// FilmReflectionU propagates measured inputs through FilmReflection (the film index is split into parts).
func FilmReflectionU[T Float](polarization Polarization, ambient, filmIndexRe, filmIndexIm, thickness, substrateRe, substrateIm, wavelength, angle Measured[T]) (ComplexResult[T], error) {
	return filmU(false, polarization, ambient, filmIndexRe, filmIndexIm, thickness, substrateRe, substrateIm, wavelength, angle)
}

// FilmReflectionPropagate takes values [ambient, film.re, film.im, thickness, substrate.re, substrate.im, wavelength, angle].
func FilmReflectionPropagate[T Float](polarization Polarization, values, stdDev []T, correlation [][]T) (ComplexResult[T], error) {
	return filmRun(false, polarization, values, stdDev, correlation)
}

// FilmTransmissionU propagates measured inputs through FilmTransmission.
func FilmTransmissionU[T Float](polarization Polarization, ambient, filmIndexRe, filmIndexIm, thickness, substrateRe, substrateIm, wavelength, angle Measured[T]) (ComplexResult[T], error) {
	return filmU(true, polarization, ambient, filmIndexRe, filmIndexIm, thickness, substrateRe, substrateIm, wavelength, angle)
}

// FilmTransmissionPropagate takes the values of FilmReflectionPropagate.
func FilmTransmissionPropagate[T Float](polarization Polarization, values, stdDev []T, correlation [][]T) (ComplexResult[T], error) {
	return filmRun(true, polarization, values, stdDev, correlation)
}

var phaseNames = []string{"ambient", "film.index.re", "film.index.im", "film.thickness", "wavelength", "angle"}

func phaseRun[T Float](v, u []T, r [][]T) (ComplexResult[T], error) {
	if len(v) != 6 || len(u) != 6 {
		return ComplexResult[T]{}, &InvalidInputError{Name: "values", Reason: "length differs from the input count"}
	}
	nominal, err := FilmPhaseThickness(v[0], Layer[T]{Index: NewComplex(v[1], v[2]), Thickness: v[3]}, v[4], v[5])
	if err != nil {
		return ComplexResult[T]{}, err
	}
	l, err := factorU(u, r, phaseNames)
	if err != nil {
		return ComplexResult[T]{}, err
	}
	x := dualSeeds(v)
	xi := x[0].mul(x[5].sin())
	beta := qF(zd{x[1], x[2]}, xi).scaleBy(dualConst(2*math.Pi, 6).mul(x[3].div(x[4])))
	return complexOut(nominal, beta, u, l, limits(v, u, phaseNames, 5), true, phaseNames)
}

// FilmPhaseThicknessU propagates measured inputs through FilmPhaseThickness.
func FilmPhaseThicknessU[T Float](ambient, filmIndexRe, filmIndexIm, thickness, wavelength, angle Measured[T]) (ComplexResult[T], error) {
	v, u := measuredSplit(ambient, filmIndexRe, filmIndexIm, thickness, wavelength, angle)
	return phaseRun(v, u, nil)
}

// FilmPhaseThicknessPropagate takes values [ambient, film.re, film.im, thickness, wavelength, angle].
func FilmPhaseThicknessPropagate[T Float](values, stdDev []T, correlation [][]T) (ComplexResult[T], error) {
	return phaseRun(values, stdDev, correlation)
}

var slabNames = []string{"ambient", "slab.index.re", "slab.index.im", "slab.thickness", "exit", "wavelength", "angle"}

func slabSpec[T Float](transmittance bool, p Polarization) runSpec[T] {
	plain := func(v []T) (T, error) {
		slab := Layer[T]{Index: NewComplex(v[1], v[2]), Thickness: v[3]}
		if transmittance {
			return SlabTransmittance(p, v[0], slab, v[4], v[5], v[6])
		}
		return SlabReflectance(p, v[0], slab, v[4], v[5], v[6])
	}
	return runSpec[T]{
		names: slabNames, angle: 6, plainFirst: true, plain: plain,
		slope: func(v []float64, _ func([]float64) float64) []float64 {
			x := dualSeeds(v)
			xi := x[0].mul(x[6].sin())
			n0, ne, slab := zdReal(x[0]), zdReal(x[4]), zd{x[1], x[2]}
			bare := func(ni, nt zd) (dual, dual) {
				r, t := coeffsF(p, ni, nt, xi)
				return normSqrF(r), powerF(p, t, ni, nt, xi)
			}
			fr, ft := bare(n0, slab)
			frb, _ := bare(slab, n0)
			br, bt := bare(slab, ne)
			q := qF(slab, xi)
			in := dualConst(4*math.Pi, len(x)).mul(x[3].div(x[5])).mul(q.im).scale(-1).exp()
			if transmittance {
				return cascadeT(ft, frb, br, bt, in).g
			}
			_, ftb := bare(slab, n0)
			return cascadeR([]dual{fr, ft, frb, ftb, br, in}).g
		},
	}
}

// SlabReflectanceU propagates measured inputs through SlabReflectance.
func SlabReflectanceU[T Float](polarization Polarization, ambient, indexRe, indexIm, thickness, exit, wavelength, angle Measured[T]) (Result[T], error) {
	return uFormFull(slabSpec[T](false, polarization), ambient, indexRe, indexIm, thickness, exit, wavelength, angle)
}

// SlabReflectancePropagate takes values [ambient, slab.re, slab.im, thickness, exit, wavelength, angle].
func SlabReflectancePropagate[T Float](polarization Polarization, values, stdDev []T, correlation [][]T) (Result[T], error) {
	return propagateOne(slabSpec[T](false, polarization), values, stdDev, correlation, true)
}

// SlabTransmittanceU propagates measured inputs through SlabTransmittance.
func SlabTransmittanceU[T Float](polarization Polarization, ambient, indexRe, indexIm, thickness, exit, wavelength, angle Measured[T]) (Result[T], error) {
	return uFormFull(slabSpec[T](true, polarization), ambient, indexRe, indexIm, thickness, exit, wavelength, angle)
}

// SlabTransmittancePropagate takes the values of SlabReflectancePropagate.
func SlabTransmittancePropagate[T Float](polarization Polarization, values, stdDev []T, correlation [][]T) (Result[T], error) {
	return propagateOne(slabSpec[T](true, polarization), values, stdDev, correlation, true)
}

// uFormFull is uForm with the full-gradient rule of the Rust U form (it calls the propagate form).
func uFormFull[T Float](s runSpec[T], m ...Measured[T]) (Result[T], error) {
	v, u := measuredSplit(m...)
	return propagateOne(s, v, u, nil, true)
}
