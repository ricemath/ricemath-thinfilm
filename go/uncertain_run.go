package thinfilm

import "math"

// This file holds the shared driver for the U and Propagate forms. It follows
// the Rust driver in src/uncertain: validate standard deviations and the
// correlation, call the plain function, form the analytic gradient in float64,
// add warnings, and build the output.

// edgeFunc returns the distance of the nominal point to a seam and the gradient
// of that distance. ok is false when the function has no such seam.
type edgeFunc func(v []float64) (distance float64, gradient []float64)

// runSpec describes one scalar output of a scoped function.
type runSpec[T Float] struct {
	names []string
	angle int // index of the angle input, or -1
	plain func(v []T) (T, error)
	// slope returns the gradient; dev gives the standard deviation of a gradient.
	slope func(v []float64, dev func(g []float64) float64) []float64
	edge  edgeFunc // nil when there is no seam warning
	seam  string
	// plainFirst calls the plain function before the standard deviation check.
	plainFirst bool
	// unit adds a warning for an interval that reaches 1 (unit-interval inputs).
	unit bool
}

func measuredSplit[T Float](m ...Measured[T]) (v, u []T) {
	v, u = make([]T, len(m)), make([]T, len(m))
	for i, x := range m {
		v[i], u[i] = x.Value, x.StdDev
	}
	return v, u
}

func toF64[T Float](v []T) []float64 {
	o := make([]float64, len(v))
	for i, x := range v {
		o[i] = float64(x)
	}
	return o
}

// factorU checks the standard deviations by name, then the correlation.
func factorU[T Float](u []T, r [][]T, names []string) ([][]float64, error) {
	for i, sd := range u {
		if err := checkStdDev(names[i], sd); err != nil {
			return nil, err
		}
	}
	return checkCorrelation(r, len(u))
}

func deviation64[T Float](g []float64, u []T, l [][]float64) float64 {
	total := 0.0
	for j := range g {
		v := 0.0
		for i := range g {
			if u[i] > 0 {
				v += g[i] * float64(u[i]) * l[i][j]
			}
		}
		total = math.Hypot(total, v)
	}
	return total
}

// limits warns when the two-standard-deviation interval reaches zero or, for
// the angle input, pi/2.
func limits[T Float](v, u []T, names []string, angle int) *Warning {
	for i, x := range v {
		if u[i] > 0 {
			lo := float64(x) - 2*float64(u[i])
			hi := float64(x) + 2*float64(u[i])
			if lo <= 0 || (i == angle && hi >= math.Pi/2) {
				return &Warning{Kind: WarningNearLimit, Input: names[i]}
			}
		}
	}
	return nil
}

func outputF64[T Float](value T, g []float64, u []T, l [][]float64, w *Warning, full bool, names []string) (Result[T], error) {
	okSlope := func(s float64) bool { return !math.IsInf(s, 0) && !math.IsNaN(s) && isFinite(T(s)) }
	for i, s := range g {
		if (full || u[i] > 0) && !okSlope(s) {
			return unavailableResult[T](names[i]), &UnavailableError{Reason: names[i]}
		}
	}
	sd := T(deviation64(g, u, l))
	if !isFinite(sd) {
		reason := "input uncertainty gives a nonfinite std_dev"
		return unavailableResult[T](reason), &UnavailableError{Reason: reason}
	}
	gc := make([]T, len(g))
	for i, s := range g {
		if !math.IsInf(s, 0) && !math.IsNaN(s) {
			gc[i] = T(s)
		}
	}
	return Result[T]{Value: value, StdDev: sd, Gradient: gc, Warning: w}, nil
}

// propagateOne runs one scalar output. A single-output call with no available
// output returns the *UnavailableError, as the Rust call does.
func propagateOne[T Float](s runSpec[T], v, u []T, r [][]T, full bool) (Result[T], error) {
	n := len(s.names)
	if len(v) != n || len(u) != n {
		return Result[T]{}, &InvalidInputError{Name: "values", Reason: "length differs from the input count"}
	}
	var nominal T
	var err error
	if s.plainFirst {
		if nominal, err = s.plain(v); err != nil {
			return Result[T]{}, err
		}
	}
	l, err := factorU(u, r, s.names)
	if err != nil {
		return Result[T]{}, err
	}
	if !s.plainFirst {
		if nominal, err = s.plain(v); err != nil {
			return Result[T]{}, err
		}
	}
	vv := toF64(v)
	g := s.slope(vv, func(g []float64) float64 { return deviation64(g[:n], u, l) })[:n]
	w := limits(v, u, s.names, s.angle)
	for i := 0; w == nil && s.unit && i < n; i++ {
		if u[i] > 0 && float64(v[i])+2*float64(u[i]) >= 1 {
			w = &Warning{Kind: WarningNearLimit, Input: s.names[i]}
		}
	}
	if s.edge != nil {
		d, eg := s.edge(vv)
		anyU := false
		for _, sd := range u {
			anyU = anyU || sd > 0
		}
		if anyU && math.Abs(d) <= 2*deviation64(eg[:n], u, l) && w == nil {
			w = &Warning{Kind: WarningNearLimit, Input: s.seam}
		}
	}
	res, err := outputF64(nominal, g, u, l, w, full, s.names)
	if err != nil {
		return Result[T]{}, err
	}
	return res, nil
}

func uForm[T Float](s runSpec[T], m ...Measured[T]) (Result[T], error) {
	v, u := measuredSplit(m...)
	return propagateOne(s, v, u, nil, false)
}
