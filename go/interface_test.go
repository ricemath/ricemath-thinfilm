package thinfilm

import (
	"math"
	"testing"

	"github.com/ricemath/ricemath-thinfilm-rust/go/internal/fixture"
)

func TestInterfaceReplay(t *testing.T) { interfaceReplay[float64](t); interfaceReplay[float32](t) }
func interfaceReplay[T Float](t *testing.T) {
	for _, c := range []struct {
		name       string
		rows, errs int
	}{
		{"normal_index", 90, 10}, {"fresnel_reflection", 269, 17}, {"fresnel_transmission", 269, 17}, {"interface_reflectance", 143, 17}, {"interface_transmittance", 143, 17},
	} {
		r := replay[T](t, "fixtures/values", c.name, func(v string, a []T) (T, error) {
			if c.name == "normal_index" {
				z, e := NormalIndex(fixtureComplex(a), a[2])
				return part(v, z), e
			}
			p, ni, nt := pol(v), fixtureComplex(a), fixtureComplex(a[2:])
			switch c.name {
			case "interface_reflectance":
				return InterfaceReflectance(p, ni, nt, a[4])
			case "interface_transmittance":
				return InterfaceTransmittance(p, ni, nt, a[4])
			case "fresnel_reflection":
				z, e := FresnelReflection(p, ni, nt, a[4])
				return part(v, z), e
			default:
				z, e := FresnelTransmission(p, ni, nt, a[4])
				return part(v, z), e
			}
		})
		require(t, r.Rows == c.rows && r.ErrorRows == c.errs, "interface replay counts")
	}
}

func TestDebyeWallerReflectionReplay(t *testing.T) { roughReplay[float64](t); roughReplay[float32](t) }

func roughCall[T Float](name string, p Polarization, a []T) (Complex[T], error) {
	ni, nt := fixtureComplex(a), fixtureComplex(a[2:])
	switch name {
	case "rough_reflection":
		return RoughReflection(p, ni, nt, a[4], a[5], a[6])
	case "debye_waller_reflection":
		return DebyeWallerReflection(p, ni, nt, a[4], a[5], a[6])
	case "rough_transmission":
		return RoughTransmission(p, ni, nt, a[4], a[5], a[6])
	default:
		r, e := RoughInterfaceReflectance(p, ni, nt, a[4], a[5], a[6])
		return ComplexReal(r), e
	}
}

func roughReplay[T Float](t *testing.T) {
	suffix := ".tsv"
	if is32[T]() {
		suffix = "_f32.tsv"
	}
	table := must(fixture.Read("../tests/data/rough" + suffix))
	counts := map[string]int{}
	errs := 0
	for _, c := range table.Rows {
		a := args[T](c[2])
		p := pol(c[1])
		got, e := roughCall(c[0], p, a)
		if c[3] != "-" {
			expectError(t, e, c[3])
			errs++
			continue
		}
		if e != nil {
			t.Fatal(e)
		}
		counts[c[0]]++
		if a[6] == 0 {
			want := must(FresnelReflection(p, fixtureComplex(a), fixtureComplex(a[2:]), a[4]))
			if c[0] == "rough_transmission" {
				want = must(FresnelTransmission(p, fixtureComplex(a), fixtureComplex(a[2:]), a[4]))
			}
			if c[0] == "rough_interface_reflectance" {
				want = ComplexReal(want.NormSqr())
			}
			require(t, math.Float64bits(float64(got.Re)) == math.Float64bits(float64(want.Re)) && math.Float64bits(float64(got.Im)) == math.Float64bits(float64(want.Im)), "zero roughness bits")
		}
		double := must(roughCall(c[0], p, args[float64](c[2])))
		o, x := args[float64](c[4]), args[float64](c[8])
		scale := num(c[6])
		bound := num(c[7]) * eps[T]() * scale
		for i, y := range []T{got.Re, got.Im} {
			d := []float64{double.Re, double.Im}[i]
			require(t, within(math.Abs(float64(y)-d), 32*eps[T]()*scale), "rough double agreement")
			require(t, within(math.Abs(float64(y)-o[i]), bound), "rough route O")
			require(t, within(math.Abs(x[i]-o[i]), 1e-6*math.Max(scale, 1)), "rough X oracle agreement")
			require(t, within(math.Abs(float64(y)-x[i]), bound+math.Abs(x[i]-o[i])), "rough route X")
		}
	}
	require(t, len(table.Rows) == 352 && len(counts) == 4 && errs >= 40, "rough replay counts")
	for name, n := range counts {
		require(t, n >= 30, "rough function coverage")
		t.Logf("%s %T: %d value rows; %d total error rows", name, *new(T), n, errs)
	}
}

func TestInterfaceEnergyAndReciprocity(t *testing.T) {
	air, glass := ComplexReal(1.0), ComplexReal(1.5)
	for _, p := range []Polarization{PolarizationS, PolarizationP} {
		for _, xi := range []float64{0, .2, .5, .8, .99} {
			r := must(InterfaceReflectance(p, air, glass, xi))
			tr := must(InterfaceTransmittance(p, air, glass, xi))
			back := must(InterfaceTransmittance(p, glass, air, xi))
			require(t, closeTo(r+tr, 1, 8) && closeTo(back, tr, 16), "energy and reciprocity")
		}
	}
}

func TestInterfaceBranchAndLimits(t *testing.T) {
	air, glass := ComplexReal(1.0), ComplexReal(1.5)
	q := must(NormalIndex(air, 1.5))
	require(t, abs(q.Re) <= 0 && abs(q.Im-math.Sqrt(1.25)) <= 4e-16, "evanescent branch")
	q32 := must(NormalIndex(NewComplex(float32(.05), float32(3.1)), float32(.7)))
	require(t, q32.Re > 0 && q32.Im > 0, "absorbing f32 branch")
	rs := must(FresnelReflection(PolarizationS, air, glass, 0))
	rp := must(FresnelReflection(PolarizationP, air, glass, 0))
	ts := must(FresnelTransmission(PolarizationS, air, glass, 0))
	tp := must(FresnelTransmission(PolarizationP, air, glass, 0))
	require(t, abs(rs.Re+rp.Re) <= 1e-16 && abs(rp.Im) <= 0 && abs(ts.Re-tp.Re) <= 1e-16, "normal convention")
	require(t, abs(flux(PolarizationP, glass, qOf(glass, 0))-1.5) <= 4e-16, "normal p flux")
	rb := must(FresnelReflection(PolarizationP, air, glass, math.Sin(math.Atan2(1.5, 1))))
	require(t, rb.Abs() < 1e-15, "Brewster")
	for _, p := range []Polarization{PolarizationS, PolarizationP} {
		r := must(InterfaceReflectance(p, glass, air, 1.2))
		tr := must(InterfaceTransmittance(p, glass, air, 1.2))
		require(t, closeTo(r, 1, 4) && abs(tr) <= 0, "total reflection")
		n := NewComplex(1.5, .2)
		rr := must(RoughReflection(p, n, n, .7, 550, 10))
		d := must(DebyeWallerReflection(p, n, n, .7, 550, 10))
		require(t, rr.Sub(d).Abs() <= 0, "equal wavevectors")
	}
	gold := NewComplex(.97, 1.87)
	q = must(NormalIndex(gold, .5))
	require(t, q.Re > 0 && q.Im > 0, "absorbing branch")
	rg := must(InterfaceReflectance(PolarizationS, air, gold, 0))
	require(t, rg > .4 && rg < .5, "metal reflectance")
	_, e := InterfaceTransmittance(PolarizationS, air, gold, 1.5)
	expectError(t, e, "NoValue")
	r64 := must(InterfaceReflectance(PolarizationP, air, gold, .6))
	r32 := must(InterfaceReflectance(PolarizationP, ComplexReal(float32(1)), NewComplex(float32(.97), float32(1.87)), float32(.6)))
	require(t, abs(float64(r32)/r64-1) < 1e-5, "absorbing f32")
}

func TestNormalIndexErrorOrder(t *testing.T) {
	for _, c := range []struct {
		n    Complex[float64]
		xi   float64
		name string
	}{
		{NewComplex(0.0, -1.0), -1, "index"}, {NewComplex(1.0, -1.0), math.NaN(), "index"}, {ComplexReal(1.0), -1, "tangential_index"}, {ComplexReal(math.Inf(1)), 0, "index"},
	} {
		_, e := NormalIndex(c.n, c.xi)
		expectError(t, e, c.name)
	}
	_, e := NormalIndex(ComplexReal(math.MaxFloat64), 0)
	expectError(t, e, "NoValue")
}
