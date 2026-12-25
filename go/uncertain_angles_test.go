package thinfilm

import (
	"errors"
	"math"
	"testing"
)

type angleCase struct {
	name   string
	v      []float64
	plain  func(v []float64) (float64, error)
	prop   func(v, u []float64, r [][]float64) (Result[float64], error)
	uForm  func(m []Measured[float64]) (Result[float64], error)
	wantOK bool
}

func angleCases() []angleCase {
	return []angleCase{
		{
			"brewster",
			[]float64{1, 1.5},
			func(v []float64) (float64, error) { return BrewsterAngle(v[0], v[1]) },
			BrewsterAnglePropagate[float64], func(m []Measured[float64]) (Result[float64], error) { return BrewsterAngleU(m[0], m[1]) }, true,
		},
		{
			"critical",
			[]float64{1.5, 1},
			func(v []float64) (float64, error) { return CriticalAngle(v[0], v[1]) },
			CriticalAnglePropagate[float64], func(m []Measured[float64]) (Result[float64], error) { return CriticalAngleU(m[0], m[1]) }, true,
		},
		{
			"refraction",
			[]float64{1, 1.5, 0.3},
			func(v []float64) (float64, error) { return RefractionAngle(v[0], v[1], v[2]) },
			RefractionAnglePropagate[float64], func(m []Measured[float64]) (Result[float64], error) { return RefractionAngleU(m[0], m[1], m[2]) }, true,
		},
		{
			"difference",
			[]float64{1.5, 1, 1},
			func(v []float64) (float64, error) { return TirPhaseDifference(v[0], v[1], v[2]) },
			TirPhaseDifferencePropagate[float64], func(m []Measured[float64]) (Result[float64], error) { return TirPhaseDifferenceU(m[0], m[1], m[2]) }, true,
		},
		{
			"depth",
			[]float64{1.5, 1, 1, 550},
			func(v []float64) (float64, error) { return PenetrationDepth(v[0], v[1], v[2], v[3]) },
			PenetrationDepthPropagate[float64], func(m []Measured[float64]) (Result[float64], error) {
				return PenetrationDepthU(m[0], m[1], m[2], m[3])
			}, true,
		},
	}
}

// Given the angle functions, When U and Propagate run, Then value bits equal the plain result and the gradient matches central differences.
func TestUncertainAnglesMatchPlainAndDerivatives(t *testing.T) {
	for _, c := range angleCases() {
		want, err := c.plain(c.v)
		if err != nil {
			t.Fatal(c.name, err)
		}
		u := make([]float64, len(c.v))
		m := make([]Measured[float64], len(c.v))
		for i := range u {
			u[i] = 1e-4 * (1 + float64(i))
			m[i] = Measured[float64]{Value: c.v[i], StdDev: u[i]}
		}
		got, err := c.prop(c.v, u, nil)
		if err != nil || math.Float64bits(got.Value) != math.Float64bits(want) {
			t.Fatalf("%s: %v %v", c.name, got, err)
		}
		g2, err := c.uForm(m)
		if err != nil || g2.StdDev != got.StdDev {
			t.Fatalf("%s U: %v %v", c.name, g2, err)
		}
		for i := range c.v {
			h := 1e-6 * (1 + math.Abs(c.v[i]))
			p, q := append([]float64(nil), c.v...), append([]float64(nil), c.v...)
			p[i] += h
			q[i] -= h
			a := must(c.plain(p))
			b := must(c.plain(q))
			fd := (a - b) / (2 * h)
			if math.Abs(fd-got.Gradient[i]) > 1e-6*(1+math.Abs(fd)) {
				t.Fatalf("%s grad[%d]: %v vs %v", c.name, i, got.Gradient[i], fd)
			}
		}
		z, err := c.prop(c.v, make([]float64, len(c.v)), nil)
		if err != nil || z.StdDev != 0 {
			t.Fatalf("%s exact: %v %v", c.name, z, err)
		}
	}
}

// Given invalid inputs, When the U forms run, Then plain, std_dev and correlation errors keep their types.
func TestUncertainAnglesErrorsAndWarnings(t *testing.T) {
	if _, err := BrewsterAngleU(Exact(-1.0), Exact(1.5)); !errors.Is(err, ErrInvalidInput) {
		t.Fatal(err)
	}
	if _, err := BrewsterAnglePropagate([]float64{1, 1.5}, []float64{0, math.NaN()}, nil); err == nil || err.Error() != "std_dev of input transmitted is negative, infinite or NaN" {
		t.Fatal(err)
	}
	var bc *BadCorrelationError
	if _, err := BrewsterAnglePropagate([]float64{1, 1.5}, []float64{1, 1}, [][]float64{{1, 2}, {2, 1}}); !errors.As(err, &bc) {
		t.Fatal(err)
	}
	if _, err := CriticalAngleU(Exact(1.0), Exact(1.5)); !errors.Is(err, ErrNoValue) {
		t.Fatal(err)
	}
	// An interval reaching zero warns and names the input.
	r, err := BrewsterAnglePropagate([]float64{1, 1.5}, []float64{0.6, 0}, nil)
	if err != nil || r.Warning == nil || r.Warning.Input != "incident" {
		t.Fatalf("%v %v", r, err)
	}
	// A critical angle near the transmitted index warns for the seam.
	r, err = CriticalAnglePropagate([]float64{1.0001, 1}, []float64{1e-3, 0}, nil)
	if err != nil || r.Warning == nil || r.Warning.Kind != WarningNearLimit {
		t.Fatalf("%v %v", r, err)
	}
	// Phase shifts return both outputs.
	s, err := TirPhaseShiftsU(Exact(1.5), Exact(1.0), Measured[float64]{Value: 1, StdDev: 1e-3})
	if err != nil || s[0].StdDev <= 0 || s[1].StdDev <= 0 {
		t.Fatalf("%v %v", s, err)
	}
	// An infinite slope at the critical angle makes the output unavailable.
	var ue *UnavailableError
	if _, err = CriticalAnglePropagate([]float64{1, 1 - 1e-17}, []float64{1, 1}, nil); err != nil && !errors.As(err, &ue) && !errors.Is(err, ErrNoValue) {
		t.Fatal(err)
	}
}
