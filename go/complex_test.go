package thinfilm

import (
	"math"
	"testing"

	"github.com/ricemath/ricemath-thinfilm-rust/go/internal/fixture"
)

func sameComplex(t *testing.T, z Complex[float64], re, im float64) {
	t.Helper()
	if math.Float64bits(z.Re) != math.Float64bits(re) || math.Float64bits(z.Im) != math.Float64bits(im) {
		t.Fatalf("got %+v, want (%g,%g)", z, re, im)
	}
}

func TestComplexArithmetic(t *testing.T) {
	a, b := NewComplex(1.0, 2.0), NewComplex(3.0, -1.0)
	sameComplex(t, a.Add(b), 4, 1)
	sameComplex(t, a.Sub(b), -2, 3)
	sameComplex(t, a.Mul(b), 5, 5)
	q := a.Mul(b).Div(b)
	if math.Abs(q.Re-1) > 4e-16 || math.Abs(q.Im-2) > 8e-16 {
		t.Fatal(q)
	}
	sameComplex(t, NewComplex(4.0, 2.0).Div(ComplexReal(2.0)), 2, 1)
	sameComplex(t, NewComplex(4.0, 2.0).Div(NewComplex(0.0, 2.0)), 1, -2)
	sameComplex(t, a.Neg(), -1, -2)
	sameComplex(t, a.Conj(), 1, -2)
	sameComplex(t, a.Scale(2), 2, 4)
	sameComplex(t, ComplexReal(2.5), 2.5, 0)
	if math.Abs(a.NormSqr()-5) > 0 || math.Abs(NewComplex(3.0, 4.0).Abs()-5) > 0 {
		t.Fatal("magnitudes")
	}
	s := NewComplex(float32(1e30), float32(1e30)).Div(ComplexReal(float32(1e30)))
	if !s.IsFinite() || math.Abs(float64(s.Re)-1) > 0 || a.Div(ComplexReal(0.0)).IsFinite() {
		t.Fatal("division range")
	}
	sameComplex(t, Complex[float64]{}, 0, 0)
}

func TestComplexSquareRootBranches(t *testing.T) {
	for _, tc := range [][4]float64{{4, 0, 2, 0}, {-4, 0, 0, 2}, {-4, math.Copysign(0, -1), 0, -2}, {0, 0, 0, 0}, {0, 2, 1, 1}, {-3, 4, 1, 2}, {math.Copysign(0, -1), math.Copysign(0, -1), 0, math.Copysign(0, -1)}} {
		sameComplex(t, NewComplex(tc[0], tc[1]).Sqrt(), tc[2], tc[3])
	}
	w := NewComplex(float32(3), float32(-4)).Sqrt()
	if math.Abs(float64(w.Re)-2) > 4*float64(epsilon[float32]()) || math.Abs(float64(w.Im)+1) > 4*float64(epsilon[float32]()) {
		t.Fatal(w)
	}
}

func TestComplexPhaseFactor(t *testing.T) {
	sameComplex(t, NewComplex(0.0, 0.0).Cis(), 1, 0)
	z := NewComplex(math.Pi/2, 1.0).Cis()
	if math.Abs(z.Re) > 1e-16 || math.Abs(z.Im-math.Exp(-1)) > 1e-16 {
		t.Fatal(z)
	}
	if NewComplex(1.0, 1e4).Cis().NormSqr() > 0 || NewComplex(1.0, math.NaN()).IsFinite() {
		t.Fatal("phase range")
	}
}

// The normal-index rows exercise the factored complex square root used by Rust.
func replayComplex[T Float](t *testing.T, name string) {
	t.Helper()
	table, err := fixture.Read("../tests/fixtures/" + name)
	if err != nil {
		t.Fatal(err)
	}
	count, cross := 0, 0
	for _, row := range table.Rows {
		if row[table.Col("function")] != "normal_index" || row[table.Col("error")] != "-" {
			continue
		}
		a, err := fixture.Floats(row[table.Col("args")], ";")
		if err != nil {
			t.Fatal(err)
		}
		n, xi := NewComplex(T(a[0]), T(a[1])), ComplexReal(T(a[2]))
		z := n.Sub(xi).Mul(n.Add(xi)).Sqrt()
		got := float64(z.Re)
		if row[table.Col("variant")] == "im" {
			got = float64(z.Im)
		}
		number := func(key string) float64 {
			v, ok, parseErr := fixture.Float(row[table.Col(key)])
			if parseErr != nil || !ok {
				t.Fatalf("invalid %s", key)
			}
			return v
		}
		oracle := number("o")
		bound := number("k") * float64(epsilon[T]()) * number("scale")
		if math.IsNaN(got) || math.Abs(got-oracle) > bound {
			t.Fatalf("%s: %v: %g vs %g", name, a, got, oracle)
		}
		if row[table.Col("x")] != "-" {
			x := number("x")
			if math.Abs(got-x) > bound+math.Abs(x-oracle) {
				t.Fatal("route X", a)
			}
			cross++
		}
		count++
	}
	if count == 0 || cross == 0 {
		t.Fatal("empty replay")
	}
	t.Logf("%s: route O %d, route X %d", name, count, cross)
}

func TestComplexFixtures(t *testing.T) {
	replayComplex[float64](t, "values.tsv")
	replayComplex[float32](t, "values_f32.tsv")
}
