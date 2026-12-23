package thinfilm

import (
	"fmt"
	"math"
	"strconv"
)

// Measured is a nominal value with a finite, nonnegative standard deviation.
type Measured[T Float] struct {
	Value, StdDev T
}

// NewMeasured returns a measured input. It returns *BadStdDevError for a
// negative, infinite or NaN standard deviation.
func NewMeasured[T Float](value, stdDev T) (Measured[T], error) {
	if err := checkStdDev("", stdDev); err != nil {
		return Measured[T]{}, err
	}
	return Measured[T]{Value: value, StdDev: stdDev}, nil
}

// Exact returns a measured input with zero standard deviation.
func Exact[T Float](value T) Measured[T] { return Measured[T]{Value: value} }

// BadStdDevError reports an invalid standard deviation. Input is empty for the
// constructor. It matches ErrInvalidInput.
type BadStdDevError struct{ Input string }

func (e *BadStdDevError) Error() string {
	if e.Input == "" {
		return "std_dev is negative, infinite or NaN"
	}
	return "std_dev of input " + e.Input + " is negative, infinite or NaN"
}

// Is reports whether target is ErrInvalidInput.
func (e *BadStdDevError) Is(target error) bool { return target == ErrInvalidInput }

// BadCorrelationError reports an invalid correlation matrix. It matches ErrInvalidInput.
type BadCorrelationError struct{ Reason string }

func (e *BadCorrelationError) Error() string { return "correlation matrix " + e.Reason }

// Is reports whether target is ErrInvalidInput.
func (e *BadCorrelationError) Is(target error) bool { return target == ErrInvalidInput }

// UnavailableError reports that no finite linear uncertainty can be given.
// It matches ErrNoValue.
type UnavailableError struct{ Reason string }

func (e *UnavailableError) Error() string { return "unavailable: " + e.Reason }

// Is reports whether target is ErrNoValue.
func (e *UnavailableError) Is(target error) bool { return target == ErrNoValue }

// WarningNearLimit is the kind of a warning for an input near a limit or seam.
const WarningNearLimit = "near_limit"

// Warning is a nonfatal note naming the input near a limit or seam.
type Warning struct{ Kind, Input string }

func (w Warning) String() string { return w.Kind + ": " + w.Input }

// Result is one propagated output. When it is unavailable, Value and StdDev are
// NaN, Gradient is nil and Err holds the reason.
type Result[T Float] struct {
	Value, StdDev T
	Gradient      []T
	Warning       *Warning
	Err           error
}

// String formats the result as "value +/- std_dev", with the warning if any.
func (r Result[T]) String() string {
	if r.Err != nil {
		return "NaN (" + r.Err.Error() + ")"
	}
	s := fmtFloat(r.Value) + " +/- " + fmtFloat(r.StdDev)
	if r.Warning != nil {
		s += " (warning: " + r.Warning.String() + ")"
	}
	return s
}

func fmtFloat[T Float](x T) string { return strconv.FormatFloat(float64(x), 'g', -1, 64) }

func nan[T Float]() T { return T(math.NaN()) }

func unavailableResult[T Float](reason string) Result[T] {
	return Result[T]{Value: nan[T](), StdDev: nan[T](), Err: &UnavailableError{Reason: reason}}
}

func checkStdDev[T Float](input string, sd T) error {
	if !isFinite(sd) || sd < 0 {
		return &BadStdDevError{Input: input}
	}
	return nil
}

func validateMatrix[T Float](r [][]T, n int) error {
	bad := func(reason string) error { return &BadCorrelationError{Reason: reason} }
	if len(r) != n {
		return bad("has invalid dimensions")
	}
	for _, row := range r {
		if len(row) != n {
			return bad("has invalid dimensions")
		}
	}
	for i := 0; i < n; i++ {
		for j := 0; j < n; j++ {
			e := r[i][j]
			switch {
			case !isFinite(e):
				return bad("is not finite")
			case e != r[j][i]:
				return bad("is not symmetric")
			case i == j && e != 1:
				return bad("diagonal is not 1")
			case abs(e) > 1:
				return bad("is not positive semidefinite")
			}
		}
	}
	return nil
}

// checkCorrelation validates r and returns its lower Cholesky factor. A zero
// pivot allows a zero residual column (positive semidefinite, including rank one).
func checkCorrelation[T Float](r [][]T, n int) ([][]float64, error) {
	l := make([][]float64, n)
	for i := range l {
		l[i] = make([]float64, n)
	}
	if r == nil {
		for i := range l {
			l[i][i] = 1
		}
		return l, nil
	}
	if err := validateMatrix(r, n); err != nil {
		return nil, err
	}
	bad := func(reason string) error { return &BadCorrelationError{Reason: reason} }
	const tol = 64 * 0x1p-52
	for i := 0; i < n; i++ {
		for j := 0; j <= i; j++ {
			x := float64(r[i][j])
			for k := 0; k < j; k++ {
				x -= l[i][k] * l[j][k]
			}
			switch {
			case i == j:
				if x < -tol {
					return nil, bad("is not positive semidefinite")
				}
				l[i][j] = math.Sqrt(math.Max(x, 0))
			case l[j][j] > 0:
				l[i][j] = x / l[j][j]
			case math.Abs(x) > tol:
				return nil, bad("is not positive semidefinite")
			}
		}
	}
	return l, nil
}

// Deviation returns sqrt(sum g[i] g[j] u[i] u[j] r[i][j]). A nil r is the
// identity. Inputs with zero standard deviation add nothing, even if their
// gradient is not finite. Names label the inputs in errors; it may be nil.
func Deviation[T Float](g, u []T, r [][]T, names []string) (T, error) {
	n := len(g)
	if len(u) != n {
		return nan[T](), &InvalidInputError{Name: "std_dev", Reason: "length differs from gradient"}
	}
	for i, sd := range u {
		name := ""
		if i < len(names) {
			name = names[i]
		}
		if err := checkStdDev(name, sd); err != nil {
			return nan[T](), err
		}
	}
	l, err := checkCorrelation(r, n)
	if err != nil {
		return nan[T](), err
	}
	total := 0.0
	for j := 0; j < n; j++ {
		v := 0.0
		for i := 0; i < n; i++ {
			if u[i] > 0 {
				v += float64(g[i]) * float64(u[i]) * l[i][j]
			}
		}
		total = math.Hypot(total, v)
	}
	return T(total), nil
}

// Range is the permitted interval of one input. Set HasMin or HasMax to use a
// bound. Min and Max are closed bounds for the nominal value.
type Range[T Float] struct {
	Min, Max       T
	HasMin, HasMax bool
}

// CheckRanges applies the plain-call range check to each nominal value and a
// warning check to its two-standard-deviation interval. A nominal value outside
// its range returns *InvalidInputError. An interval that only crosses a bound
// returns a near_limit warning for the first such input. A nil entry in
// ranges, or an input with zero standard deviation, is not warned.
func CheckRanges[T Float](values, u []T, ranges []*Range[T], names []string) (*Warning, error) {
	var w *Warning
	for i, x := range values {
		if i >= len(ranges) || ranges[i] == nil {
			continue
		}
		rg := ranges[i]
		if isNaN(x) || (rg.HasMin && x < rg.Min) || (rg.HasMax && x > rg.Max) {
			return nil, &InvalidInputError{Name: names[i], Reason: "out of range"}
		}
		if w == nil && u[i] > 0 {
			d := 2 * float64(u[i])
			if (rg.HasMin && float64(x)-d < float64(rg.Min)) || (rg.HasMax && float64(x)+d > float64(rg.Max)) {
				w = &Warning{Kind: WarningNearLimit, Input: names[i]}
			}
		}
	}
	return w, nil
}

// Output builds one propagated result. A nonfinite slope of an input with a
// nonzero standard deviation (any input if full is true) makes it unavailable.
func Output[T Float](value T, g, u []T, r [][]T, w *Warning, full bool, names []string) (Result[T], error) {
	sd, err := Deviation(g, u, r, names)
	if err != nil {
		return Result[T]{}, err
	}
	for i, s := range g {
		if (full || u[i] > 0) && !isFinite(s) {
			reason := "input"
			if i < len(names) {
				reason = names[i]
			}
			return unavailableResult[T](reason), nil
		}
	}
	if !isFinite(sd) {
		return unavailableResult[T]("input uncertainty gives a nonfinite std_dev"), nil
	}
	gc := make([]T, len(g))
	for i, s := range g {
		if isFinite(s) {
			gc[i] = s
		}
	}
	return Result[T]{Value: value, StdDev: sd, Gradient: gc, Warning: w}, nil
}

// Corners compares the complete gradients of every side combination of the
// seams near their branch quantities. The combination with the largest
// standard deviation u wins. If step is at most 0.01*u, the result has
// StdDev u + step, a gradient scaled by (u + step)/u (unscaled for u = 0) and a
// near_limit warning naming seam. If step is larger the output is unavailable.
func Corners[T Float](value T, candidates [][]T, u []T, r [][]T, step T, seam string, names []string) (Result[T], error) {
	if len(candidates) == 0 {
		return Result[T]{}, &InvalidInputError{Name: "candidates", Reason: "empty"}
	}
	bestU, best := T(math.Inf(-1)), -1
	for k, g := range candidates {
		sd, err := Deviation(g, u, r, names)
		if err != nil {
			return Result[T]{}, err
		}
		if isFinite(sd) && sd > bestU {
			bestU, best = sd, k
		}
	}
	if best < 0 {
		return unavailableResult[T](seam), nil
	}
	if !isFinite(step) || step < 0 || step > 0.01*bestU || (bestU == 0 && step != 0) {
		return unavailableResult[T](seam + " is a jump"), nil
	}
	scale := T(1)
	if bestU > 0 {
		scale = (bestU + step) / bestU
	}
	g := make([]T, len(candidates[best]))
	for i, s := range candidates[best] {
		if isFinite(s) {
			g[i] = s * scale
		}
	}
	return Result[T]{
		Value: value, StdDev: bestU + step, Gradient: g,
		Warning: &Warning{Kind: WarningNearLimit, Input: seam},
	}, nil
}

// Available returns results unchanged if at least one has no Err. Otherwise it
// returns *UnavailableError naming the first reason.
func Available[T Float](results ...Result[T]) ([]Result[T], error) {
	for _, r := range results {
		if r.Err == nil {
			return results, nil
		}
	}
	reason := "no output"
	if len(results) > 0 {
		reason = fmt.Sprint(results[0].Err)
	}
	return results, &UnavailableError{Reason: reason}
}
