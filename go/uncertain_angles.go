package thinfilm

import "math"

// Analytic derivatives of the lossless-interface angles, ported from
// src/uncertain/angles.rs. Angles are in radians; indices and the wavelength
// keep the units of the plain call.

var angleNames = []string{"incident", "transmitted", "angle", "wavelength"}

type angleKind int

const (
	kindBrewster angleKind = iota
	kindCritical
	kindRefraction
	kindPhaseS
	kindPhaseP
	kindDifference
	kindDepth
)

func angleSlopes(kind angleKind, v []float64) []float64 {
	a, b := v[0], v[1]
	n := b / a
	switch kind {
	case kindBrewster:
		h := math.Hypot(a, b)
		return []float64{-(b / h) / h, (a / h) / h, 0, 0}
	case kindCritical:
		h := math.Sqrt((1 - n) * (1 + n))
		return []float64{-n / (a * h), 1 / (a * h), 0, 0}
	case kindRefraction:
		sn, cs := math.Sin(v[2]), math.Cos(v[2])
		s := a * sn / b
		h := math.Sqrt((1 - s) * (1 + s))
		return []float64{sn / (b * h), -s / (b * h), (a / b) * cs / h, 0}
	case kindPhaseS, kindPhaseP, kindDifference, kindDepth:
		return tirSlopes(kind, v)
	}
	return nil
}

func tirSlopes(kind angleKind, v []float64) []float64 {
	a, b := v[0], v[1]
	angle, wavelength := 0.0, 1.0
	if len(v) > 2 {
		angle = v[2]
	}
	if len(v) > 3 {
		wavelength = v[3]
	}
	n := b / a
	sn, cs := math.Sin(angle), math.Cos(angle)
	w := math.Sqrt(sn*sn - n*n)
	dn := [4]float64{-n / a, 1 / a, 0, 0}
	var gs, gp, depth [4]float64
	y := wavelength / (2 * math.Pi * a * w)
	for i := 0; i < 4; i++ {
		da := 0.0
		if i == 2 {
			da = 1
		}
		dw := (sn*cs*da - n*dn[i]) / w
		gs[i] = -2 * (cs*dw + w*sn*da) / (cs*cs + w*w)
		d := n * n * cs
		gp[i] = -2 * (d*dw - w*(2*n*cs*dn[i]-n*n*sn*da)) / (d*d + w*w)
		depth[i] = -y * dw / w
		if i == 0 {
			depth[i] -= y / a
		}
		if i == 3 {
			depth[i] += 1 / (2 * math.Pi * a * w)
		}
	}
	switch kind {
	case kindPhaseS:
		return gs[:]
	case kindPhaseP:
		return gp[:]
	case kindDifference:
		o := make([]float64, 4)
		for i := range o {
			o[i] = gp[i] - gs[i]
		}
		return o
	case kindBrewster, kindCritical, kindRefraction, kindDepth:
		return depth[:]
	}
	return depth[:]
}

func angleSpec[T Float](kind angleKind, n int, plain func(v []T) (T, error)) runSpec[T] {
	s := runSpec[T]{
		names: angleNames[:n], angle: -1, plain: plain, seam: "incident sin(angle) = transmitted",
		slope: func(v []float64, _ func([]float64) float64) []float64 { return angleSlopes(kind, v) },
	}
	if n >= 3 {
		s.angle = 2
	}
	switch kind {
	case kindBrewster, kindPhaseS, kindPhaseP, kindDifference, kindDepth:
	case kindCritical:
		s.edge = func(v []float64) (float64, []float64) { return v[0] - v[1], []float64{-1, 1, 0, 0} }
	case kindRefraction:
		s.edge = func(v []float64) (float64, []float64) {
			return v[1] - v[0]*math.Sin(v[2]), []float64{-math.Sin(v[2]), 1, -v[0] * math.Cos(v[2]), 0}
		}
	}
	return s
}

func brewsterSpec[T Float]() runSpec[T] {
	return angleSpec(kindBrewster, 2, func(v []T) (T, error) { return BrewsterAngle(v[0], v[1]) })
}

func criticalSpec[T Float]() runSpec[T] {
	return angleSpec(kindCritical, 2, func(v []T) (T, error) { return CriticalAngle(v[0], v[1]) })
}

func refractionSpec[T Float]() runSpec[T] {
	return angleSpec(kindRefraction, 3, func(v []T) (T, error) { return RefractionAngle(v[0], v[1], v[2]) })
}

func differenceSpec[T Float]() runSpec[T] {
	return angleSpec(kindDifference, 3, func(v []T) (T, error) { return TirPhaseDifference(v[0], v[1], v[2]) })
}

func depthSpec[T Float]() runSpec[T] {
	return angleSpec(kindDepth, 4, func(v []T) (T, error) { return PenetrationDepth(v[0], v[1], v[2], v[3]) })
}

func phaseSpec[T Float](kind angleKind, k int) runSpec[T] {
	return angleSpec(kind, 3, func(v []T) (T, error) {
		r, err := TirPhaseShifts(v[0], v[1], v[2])
		return r[k], err
	})
}

// BrewsterAngleU propagates measured inputs through BrewsterAngle.
func BrewsterAngleU[T Float](incident, transmitted Measured[T]) (Result[T], error) {
	return uForm(brewsterSpec[T](), incident, transmitted)
}

// BrewsterAnglePropagate takes values [incident, transmitted], their standard
// deviations and an optional correlation matrix (nil is the identity).
func BrewsterAnglePropagate[T Float](values, stdDev []T, correlation [][]T) (Result[T], error) {
	return propagateOne(brewsterSpec[T](), values, stdDev, correlation, true)
}

// CriticalAngleU propagates measured inputs through CriticalAngle.
func CriticalAngleU[T Float](incident, transmitted Measured[T]) (Result[T], error) {
	return uForm(criticalSpec[T](), incident, transmitted)
}

// CriticalAnglePropagate takes values [incident, transmitted].
func CriticalAnglePropagate[T Float](values, stdDev []T, correlation [][]T) (Result[T], error) {
	return propagateOne(criticalSpec[T](), values, stdDev, correlation, true)
}

// RefractionAngleU propagates measured inputs through RefractionAngle.
func RefractionAngleU[T Float](incident, transmitted, angle Measured[T]) (Result[T], error) {
	return uForm(refractionSpec[T](), incident, transmitted, angle)
}

// RefractionAnglePropagate takes values [incident, transmitted, angle].
func RefractionAnglePropagate[T Float](values, stdDev []T, correlation [][]T) (Result[T], error) {
	return propagateOne(refractionSpec[T](), values, stdDev, correlation, true)
}

// TirPhaseDifferenceU propagates measured inputs through TirPhaseDifference.
func TirPhaseDifferenceU[T Float](incident, transmitted, angle Measured[T]) (Result[T], error) {
	return uForm(differenceSpec[T](), incident, transmitted, angle)
}

// TirPhaseDifferencePropagate takes values [incident, transmitted, angle].
func TirPhaseDifferencePropagate[T Float](values, stdDev []T, correlation [][]T) (Result[T], error) {
	return propagateOne(differenceSpec[T](), values, stdDev, correlation, true)
}

// PenetrationDepthU propagates measured inputs through PenetrationDepth.
func PenetrationDepthU[T Float](incident, transmitted, angle, wavelength Measured[T]) (Result[T], error) {
	return uForm(depthSpec[T](), incident, transmitted, angle, wavelength)
}

// PenetrationDepthPropagate takes values [incident, transmitted, angle, wavelength].
func PenetrationDepthPropagate[T Float](values, stdDev []T, correlation [][]T) (Result[T], error) {
	return propagateOne(depthSpec[T](), values, stdDev, correlation, true)
}

func tirShifts[T Float](v, u []T, r [][]T, full bool) ([2]Result[T], error) {
	var out [2]Result[T]
	var err error
	if out[0], err = propagateOne(phaseSpec[T](kindPhaseS, 0), v, u, r, full); err != nil {
		return [2]Result[T]{}, err
	}
	if out[1], err = propagateOne(phaseSpec[T](kindPhaseP, 1), v, u, r, full); err != nil {
		return [2]Result[T]{}, err
	}
	return out, nil
}

// TirPhaseShiftsU returns the s and p phase results in that order.
func TirPhaseShiftsU[T Float](incident, transmitted, angle Measured[T]) ([2]Result[T], error) {
	v, u := measuredSplit(incident, transmitted, angle)
	return tirShifts(v, u, nil, false)
}

// TirPhaseShiftsPropagate takes values [incident, transmitted, angle].
func TirPhaseShiftsPropagate[T Float](values, stdDev []T, correlation [][]T) ([2]Result[T], error) {
	return tirShifts(values, stdDev, correlation, true)
}
