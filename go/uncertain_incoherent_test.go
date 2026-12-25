package thinfilm

import (
	"math"
	"testing"
)

// Given an absorbing layer, When InternalTransmittancePropagate runs, Then the value bits equal the plain call, the gradient matches central differences, a correlation changes the variance and a near-zero input warns.
func TestUncertainInternalTransmittance(t *testing.T) {
	v := []float64{1.5, 0.001, 1000, 0.2, 550}
	plain := func(v []float64) float64 {
		return must(InternalTransmittance(Layer[float64]{Index: Complex[float64]{Re: v[0], Im: v[1]}, Thickness: v[2]}, v[3], v[4]))
	}
	u := []float64{1e-3, 1e-4, 1, 1e-3, 0.5}
	r, err := InternalTransmittancePropagate(v, u, nil)
	if err != nil || math.Float64bits(r.Value) != math.Float64bits(plain(v)) || !(r.StdDev > 0) {
		t.Fatalf("%v %v", r, err)
	}
	for i := range v {
		h := 1e-6 * math.Abs(v[i])
		p, q := append([]float64(nil), v...), append([]float64(nil), v...)
		p[i] += h
		q[i] -= h
		fd := (plain(p) - plain(q)) / (2 * h)
		if math.Abs(fd-r.Gradient[i]) > 1e-6*(1e-3+math.Abs(fd)) {
			t.Fatalf("grad[%d]: %v vs %v", i, r.Gradient[i], fd)
		}
	}
	// Full correlation of thickness and imaginary index: variance follows the full gradient.
	c := make([][]float64, 5)
	for i := range c {
		c[i] = make([]float64, 5)
		c[i][i] = 1
	}
	c[1][2], c[2][1] = 0.9, 0.9
	rc, err := InternalTransmittancePropagate(v, u, c)
	g := r.Gradient
	a, b := g[1]*u[1], g[2]*u[2]
	want := math.Sqrt(math.Pow(g[0]*u[0], 2) + a*a + b*b + 2*0.9*a*b + math.Pow(g[3]*u[3], 2) + math.Pow(g[4]*u[4], 2))
	if err != nil || math.Abs(rc.StdDev-want) > 1e-9*want {
		t.Fatalf("%v vs %v %v", rc.StdDev, want, err)
	}
	if err != nil || rc.StdDev == r.StdDev {
		t.Fatalf("%v %v", rc, err)
	}
	// Near zero imaginary index warns.
	w, err := InternalTransmittanceU(Exact(1.5), Measured[float64]{Value: 0.001, StdDev: 0.001}, Exact(1000.0), Exact(0.2), Exact(550.0))
	if err != nil || w.Warning == nil || w.Warning.Input != "layer.index.im" {
		t.Fatalf("%v %v", w, err)
	}
}
