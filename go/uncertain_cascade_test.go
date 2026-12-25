package thinfilm

import (
	"errors"
	"math"
	"testing"
)

// Given the cascade functions, When Propagate runs, Then bits equal the plain result, gradients match central differences and unit-interval seams warn.
func TestUncertainCascade(t *testing.T) {
	v := []float64{0.04, 0.9, 0.05, 0.92, 0.04, 0.98}
	u := []float64{1e-3, 1e-3, 1e-3, 1e-3, 1e-3, 1e-3}
	want, err := CascadeReflectance(v[0], v[1], v[2], v[3], v[4], v[5])
	if err != nil {
		t.Fatal(err)
	}
	got, err := CascadeReflectancePropagate(v, u, nil)
	if err != nil || math.Float64bits(got.Value) != math.Float64bits(want) || got.Warning != nil {
		t.Fatalf("%v %v", got, err)
	}
	for i := range v {
		h := 1e-7
		p, q := append([]float64(nil), v...), append([]float64(nil), v...)
		p[i] += h
		q[i] -= h
		a := must(CascadeReflectance(p[0], p[1], p[2], p[3], p[4], p[5]))
		b := must(CascadeReflectance(q[0], q[1], q[2], q[3], q[4], q[5]))
		if fd := (a - b) / (2 * h); math.Abs(fd-got.Gradient[i]) > 1e-6*(1+math.Abs(fd)) {
			t.Fatalf("grad[%d]: %v vs %v", i, got.Gradient[i], fd)
		}
	}
	tr, err := CascadeTransmittanceU(Exact(0.9), Measured[float64]{Value: 0.05, StdDev: 1e-3}, Exact(0.04), Exact(0.92), Measured[float64]{Value: 0.999, StdDev: 1e-3})
	if err != nil || tr.StdDev <= 0 || tr.Warning == nil || tr.Warning.Input != "internal" {
		t.Fatalf("%v %v", tr, err)
	}
	if _, err = CascadeTransmittanceU(Exact(2.0), Exact(0.05), Exact(0.04), Exact(0.92), Exact(0.9)); !errors.Is(err, ErrInvalidInput) {
		t.Fatal(err)
	}
	// An exact call gives zero standard deviation.
	z, err := CascadeReflectanceU(Exact(0.04), Exact(0.9), Exact(0.05), Exact(0.92), Exact(0.04), Exact(0.98))
	if err != nil || z.StdDev != 0 {
		t.Fatalf("%v %v", z, err)
	}
}
