package thinfilm

import (
	"errors"
	"math"
)

// V-coat thicknesses and ellipsometric NSC with uncertainty, ported from
// src/uncertain/optics.rs.

// partsOf runs outputF64 for each dual output. A part with no finite slope is
// unavailable alone; when every part is unavailable the first reason is returned.
func partsOf[T Float](nominal []T, d []dual, u []T, l [][]float64, w *Warning, full bool, names []string) ([]Result[T], error) {
	out := make([]Result[T], len(d))
	var first error
	failed := 0
	for i := range d {
		res, err := outputF64(nominal[i], d[i].g, u, l, w, full, names)
		if err != nil {
			var ue *UnavailableError
			if !errors.As(err, &ue) {
				return nil, err
			}
			res = unavailableResult[T](err.Error())
			res.Err = err
			if first == nil {
				first = err
			}
			failed++
		}
		out[i] = res
	}
	if failed == len(d) {
		return nil, first
	}
	return out, nil
}

func sdOf[T Float](d dual, u []T, l [][]float64) float64 { return deviation64(d.g, u, l) }

func anyU[T Float](u []T) bool {
	for _, sd := range u {
		if sd > 0 {
			return true
		}
	}
	return false
}

var vCoatNames = []string{"ambient", "outer", "inner", "substrate", "wavelength"}

func vCoatRun[T Float](values, u []T, r [][]T, full bool) ([2]Result[T], error) {
	if len(values) != 5 || len(u) != 5 {
		return [2]Result[T]{}, &InvalidInputError{Name: "values", Reason: "length differs from the input count"}
	}
	nominal, err := VCoatThicknesses(values[0], values[1], values[2], values[3], values[4])
	if err != nil {
		return [2]Result[T]{}, err
	}
	l, err := factorU(u, r, vCoatNames)
	if err != nil {
		return [2]Result[T]{}, err
	}
	x := dualSeeds(values)
	uncertainIndex := anyU(u[:4])
	equal4 := values[0] == values[1] && values[1] == values[2] && values[2] == values[3]
	if uncertainIndex {
		near := true
		for _, xk := range x[1:4] {
			d := xk.sub(x[0])
			near = near && math.Abs(d.v) <= 2*sdOf(d, u, l)
		}
		if near {
			return [2]Result[T]{}, &UnavailableError{Reason: "ambient, outer, inner, substrate: equal point has no single slope"}
		}
	}
	var t1, t2 dual
	var w *Warning
	if equal4 {
		g1, g2 := make([]float64, 5), make([]float64, 5)
		for i := range g1 {
			g1[i], g2[i] = math.NaN(), math.NaN()
		}
		g1[4] = 1 / (4 * float64(values[1]))
		g2[4] = 1 / (4 * float64(values[2]))
		t1 = dual{v: float64(nominal[0]), g: g1}
		t2 = dual{v: float64(nominal[1]), g: g2}
	} else {
		sqrtAbs := func(q dual) dual {
			if q.v < 0 {
				return q.scale(-1).sqrt()
			}
			return q.sqrt()
		}
		m := x[0].sqrt().mul(x[3].sqrt())
		a, b, c := x[3].sub(x[0]), x[2].sub(m), m.sub(x[1])
		p, q := x[1].mul(x[3].sqrt()), x[2].mul(x[0].sqrt())
		e := p.sub(q)
		sa := sqrtAbs(a)
		sb := sqrtAbs(b).mul(x[2].add(m).sqrt())
		sc := sqrtAbs(c).mul(m.add(x[1]).sqrt())
		se := sqrtAbs(e).mul(p.add(q).sqrt())
		twoPi := dualConst(2*math.Pi, 5)
		p1 := x[1].mul(sa.mul(sb)).atan2(se.mul(sc))
		p2 := x[2].mul(sa.mul(sc)).atan2(se.mul(sb))
		t1 = p1.div(twoPi.mul(x[1])).mul(x[4])
		t2 = p2.div(twoPi.mul(x[2])).mul(x[4])
		w = limits(values, u, vCoatNames, -1)
		if w == nil {
			for _, it := range []struct {
				d    dual
				name string
			}{
				{a, "substrate - ambient"},
				{b, "inner - sqrt(ambient substrate)"},
				{c, "sqrt(ambient substrate) - outer"},
				{e, "outer sqrt(substrate) - inner sqrt(ambient)"},
			} {
				if anyU(u) && math.Abs(it.d.v) <= 2*sdOf(it.d, u, l) {
					w = &Warning{Kind: WarningNearLimit, Input: it.name}
					break
				}
			}
		}
	}
	res, err := partsOf([]T{nominal[0], nominal[1]}, []dual{t1, t2}, u, l, w, full, vCoatNames)
	if err != nil {
		return [2]Result[T]{}, err
	}
	return [2]Result[T]{res[0], res[1]}, nil
}

// VCoatThicknessesU propagates measured inputs through VCoatThicknesses. It returns [outer, inner];
// a part without a finite slope is unavailable alone (Result.Err).
func VCoatThicknessesU[T Float](ambient, outer, inner, substrate, wavelength Measured[T]) ([2]Result[T], error) {
	v, u := measuredSplit(ambient, outer, inner, substrate, wavelength)
	return vCoatRun(v, u, nil, false)
}

// VCoatThicknessesPropagate takes values [ambient, outer, inner, substrate, wavelength].
func VCoatThicknessesPropagate[T Float](values, stdDev []T, correlation [][]T) ([2]Result[T], error) {
	return vCoatRun(values, stdDev, correlation, true)
}

var nscNames = []string{"psi", "delta"}

func nscRun[T Float](values, u []T, r [][]T, full bool) ([3]Result[T], error) {
	if len(values) != 2 || len(u) != 2 {
		return [3]Result[T]{}, &InvalidInputError{Name: "values", Reason: "length differs from the input count"}
	}
	nominal, err := EllipsometricNsc(values[0], values[1])
	if err != nil {
		return [3]Result[T]{}, err
	}
	l, err := factorU(u, r, nscNames)
	if err != nil {
		return [3]Result[T]{}, err
	}
	x := dualSeeds(values)
	twice := x[0].scale(2)
	s, c := twice.sin(), dualCos(twice)
	var w *Warning
	if u[0] > 0 && (float64(values[0])-2*float64(u[0]) <= 0 || float64(values[0])+2*float64(u[0]) >= math.Pi/2) {
		w = &Warning{Kind: WarningNearLimit, Input: "psi"}
	}
	d := []dual{c, s.mul(dualCos(x[1])), s.mul(x[1].sin())}
	res, err := partsOf(nominal[:], d, u, l, w, full, nscNames)
	if err != nil {
		return [3]Result[T]{}, err
	}
	return [3]Result[T]{res[0], res[1], res[2]}, nil
}

func dualCos(a dual) dual { return a.chain(math.Cos(a.v), -math.Sin(a.v)) }

// EllipsometricNscU propagates measured angles through EllipsometricNsc. It returns [N, S, C];
// a part without a finite slope is unavailable alone (Result.Err).
func EllipsometricNscU[T Float](psi, delta Measured[T]) ([3]Result[T], error) {
	v, u := measuredSplit(psi, delta)
	return nscRun(v, u, nil, false)
}

// EllipsometricNscPropagate takes values [psi, delta].
func EllipsometricNscPropagate[T Float](values, stdDev []T, correlation [][]T) ([3]Result[T], error) {
	return nscRun(values, stdDev, correlation, true)
}
