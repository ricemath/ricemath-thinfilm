package thinfilm

import (
	"errors"
	"math"
	"testing"
)

// Given the real film functions, When Propagate runs, Then bits equal the plain result, gradients match central differences and the film-index seam warns.
func TestUncertainFilmExtremumAndFringes(t *testing.T) {
	v := []float64{1, 1.5, 300, 0.3}
	u := []float64{1e-3, 1e-3, 1, 1e-3}
	want, _ := FilmExtremumWavelength(v[0], v[1], v[2], v[3], 2)
	got, err := FilmExtremumWavelengthPropagate(v, u, 2, nil)
	if err != nil || math.Float64bits(got.Value) != math.Float64bits(want) {
		t.Fatalf("%v %v", got, err)
	}
	f := func(v []float64) float64 { r, _ := FilmExtremumWavelength(v[0], v[1], v[2], v[3], 2); return r }
	w := []float64{1, 1.5, 0.3, 500, 600}
	fr := func(v []float64) float64 { r, _ := FilmThicknessFromFringes(v[0], v[1], v[2], v[3], v[4]); return r }
	gf, err := FilmThicknessFromFringesPropagate(w, []float64{1e-3, 1e-3, 1e-3, 1, 1}, nil)
	if err != nil {
		t.Fatal(err)
	}
	for _, c := range []struct {
		f func([]float64) float64
		v []float64
		g []float64
	}{{f, v, got.Gradient}, {fr, w, gf.Gradient}} {
		for i := range c.v {
			h := 1e-6 * (1 + math.Abs(c.v[i]))
			p, q := append([]float64(nil), c.v...), append([]float64(nil), c.v...)
			p[i] += h
			q[i] -= h
			if fd := (c.f(p) - c.f(q)) / (2 * h); math.Abs(fd-c.g[i]) > 1e-6*(1+math.Abs(fd)) {
				t.Fatalf("grad[%d]: %v vs %v", i, c.g[i], fd)
			}
		}
	}
	// Film index near the ambient sine warns for film_index.
	r, err := FilmExtremumWavelengthPropagate([]float64{1, 1.0001, 300, 1.5707}, []float64{0, 1e-3, 0, 0}, 1, nil)
	if err == nil && (r.Warning == nil || r.Warning.Input != "film_index") {
		t.Fatalf("%v", r)
	}
	if _, err = FilmExtremumWavelengthU(Exact(1.0), Exact(1.5), Exact(300.0), Exact(0.3), 1.5); !errors.Is(err, ErrInvalidInput) {
		t.Fatal(err)
	}
	if _, err = FilmThicknessFromFringesU(Exact(1.0), Exact(1.5), Exact(0.3), Exact(500.0), Exact(500.0)); !errors.Is(err, ErrInvalidInput) {
		t.Fatal(err)
	}
	if _, err = FilmThicknessFromFringesU(Exact(1.0), Exact(0.5), Exact(1.2), Exact(500.0), Exact(600.0)); !errors.Is(err, ErrNoValue) {
		t.Fatal(err)
	}
}
