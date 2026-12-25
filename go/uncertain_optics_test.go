package thinfilm

import (
	"errors"
	"math"
	"testing"
)

// Given the quarter-wave functions, When Propagate runs, Then value bits equal the plain result and gradients match central differences.
func TestUncertainOpticsMatchPlainAndDerivatives(t *testing.T) {
	cases := []struct {
		name  string
		v     []float64
		plain func(v []float64) (float64, error)
		prop  func(v, u []float64) (Result[float64], error)
	}{
		{
			"qwt",
			[]float64{2.1, 550, 0.4},
			func(v []float64) (float64, error) { return QuarterWaveThickness(v[0], v[1], v[2]) },
			func(v, u []float64) (Result[float64], error) { return QuarterWaveThicknessPropagate(v, u, nil) },
		},
		{
			"bragg",
			[]float64{2.3, 1.45, 1.0, 1.52},
			func(v []float64) (float64, error) { return BraggReflectance(v[0], v[1], 4, v[2], v[3]) },
			func(v, u []float64) (Result[float64], error) { return BraggReflectancePropagate(4, v, u, nil) },
		},
		{
			"bragg0",
			[]float64{2.3, 1.45, 1.0, 1.52},
			func(v []float64) (float64, error) { return BraggReflectance(v[0], v[1], 0, v[2], v[3]) },
			func(v, u []float64) (Result[float64], error) { return BraggReflectancePropagate(0, v, u, nil) },
		},
		{
			"idealar",
			[]float64{1, 1.52},
			func(v []float64) (float64, error) { return IdealArIndex(v[0], v[1]) },
			func(v, u []float64) (Result[float64], error) { return IdealArIndexPropagate(v, u, nil) },
		},
		{
			"qwar",
			[]float64{1, 1.38, 1.52},
			func(v []float64) (float64, error) { return QuarterWaveArReflectance(v[0], v[1], v[2]) },
			func(v, u []float64) (Result[float64], error) { return QuarterWaveArReflectancePropagate(v, u, nil) },
		},
		{
			"bandwidth",
			[]float64{2.3, 1.45},
			func(v []float64) (float64, error) { return BraggBandwidth(v[0], v[1]) },
			func(v, u []float64) (Result[float64], error) { return BraggBandwidthPropagate(v, u, nil) },
		},
	}
	for _, c := range cases {
		want, err := c.plain(c.v)
		if err != nil {
			t.Fatal(c.name, err)
		}
		u := make([]float64, len(c.v))
		for i := range u {
			u[i] = 1e-3 * c.v[i]
		}
		got, err := c.prop(c.v, u)
		if err != nil || math.Float64bits(got.Value) != math.Float64bits(want) || !(got.StdDev > 0) {
			t.Fatalf("%s: %v %v", c.name, got, err)
		}
		for i := range c.v {
			h := 1e-6 * c.v[i]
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
	}
}

// Given seams and invalid inputs, When the optics functions run, Then warnings, errors and the plain-first order follow Rust.
func TestUncertainOpticsSeamsAndErrors(t *testing.T) {
	// The plain error precedes the std_dev check.
	if _, err := IdealArIndexPropagate([]float64{-1, 1.5}, []float64{-1, 0}, nil); !errors.Is(err, ErrInvalidInput) || err.Error() != "invalid input ambient: must be greater than 0" {
		t.Fatal(err)
	}
	if _, err := IdealArIndexPropagate([]float64{1, 1.5}, []float64{-1, 0}, nil); err == nil || err.Error() != "std_dev of input ambient is negative, infinite or NaN" {
		t.Fatal(err)
	}
	// Tangential index near the index warns for that seam.
	r, err := QuarterWaveThicknessPropagate([]float64{2, 550, 1.9999}, []float64{0, 0, 1e-3}, nil)
	if err != nil || r.Warning == nil || r.Warning.Input != "tangential_index" {
		t.Fatalf("%v %v", r, err)
	}
	// Bandwidth at equal indices takes the larger side and warns for "high".
	r, err = BraggBandwidthPropagate([]float64{1.5, 1.5}, []float64{1e-3, 1e-3}, nil)
	if err != nil || r.Warning == nil || r.Warning.Input != "high" || !(r.StdDev > 0) {
		t.Fatalf("%v %v", r, err)
	}
	// All-exact inputs give zero standard deviation.
	z, err := BraggBandwidthU(Exact(2.3), Exact(1.45))
	if err != nil || z.StdDev != 0 {
		t.Fatalf("%v %v", z, err)
	}
	// Wrong value count is rejected.
	if _, err = BraggBandwidthPropagate([]float64{1}, []float64{0}, nil); !errors.Is(err, ErrInvalidInput) {
		t.Fatal(err)
	}
}
