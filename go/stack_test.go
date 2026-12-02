package thinfilm

import (
	"errors"
	"math"
	"testing"
)

// stackArgs splits fixture numbers into ambient, layers, substrate, wavelength and angle (tail extra values removed).
func stackArgs[T Float](a []T, extra int) (T, []Layer[T], Complex[T], T, T) {
	n := len(a) - extra
	return a[0], layers(a[1 : n-4]), fixtureComplex(a[n-4 : n-2]), a[n-2], a[n-1]
}

type stackComplexFn[T Float] func(Polarization, T, []Layer[T], Complex[T], T, T) (Complex[T], error)
type stackRealFn[T Float] func(Polarization, T, []Layer[T], Complex[T], T, T) (T, error)

func stackReplay[T Float](t *testing.T, name string, rows int, call func(Polarization, string, []T) (T, error)) {
	t.Helper()
	r := replay[T](t, "fixtures/values", name, func(v string, a []T) (T, error) { return call(pol(v), v, a) })
	require(t, r.Rows == rows && r.ErrorRows == 20, name+" row counts")
}

func stackComplexCall[T Float](f stackComplexFn[T]) func(Polarization, string, []T) (T, error) {
	return func(p Polarization, v string, a []T) (T, error) {
		amb, ls, sub, wl, ang := stackArgs(a, 0)
		z, e := f(p, amb, ls, sub, wl, ang)
		if e != nil {
			return 0, e
		}
		return part(v, z), nil
	}
}

func stackRealCall[T Float](f stackRealFn[T]) func(Polarization, string, []T) (T, error) {
	return func(p Polarization, _ string, a []T) (T, error) {
		amb, ls, sub, wl, ang := stackArgs(a, 0)
		return f(p, amb, ls, sub, wl, ang)
	}
}

func stackValuesReplay[T Float](t *testing.T) {
	t.Helper()
	tn, ab := 80, 88
	if is32[T]() {
		tn, ab = 72, 56
	}
	stackReplay(t, "stack_reflection", 156+20, stackComplexCall(StackReflection[T]))
	stackReplay(t, "stack_transmission", 140+20, stackComplexCall(StackTransmission[T]))
	stackReplay(t, "stack_reflectance", 88+20, stackRealCall(StackReflectance[T]))
	stackReplay(t, "stack_transmittance", tn+20, stackRealCall(StackTransmittance[T]))
	stackReplay(t, "stack_absorptance", ab+20, stackRealCall(StackAbsorptance[T]))
}

func TestStackReflectionTransmissionReflectanceTransmittanceAbsorptanceReplay(t *testing.T) {
	stackValuesReplay[float64](t)
	stackValuesReplay[float32](t)
}

func layerIndex(v string) int {
	for i := 0; i < len(v); i++ {
		if v[i] == '.' {
			return int(num(v[i+1:]))
		}
	}
	panic("no layer in " + v)
}

func stackLayerReplay[T Float](t *testing.T, rows int) {
	t.Helper()
	total := 0
	one := func(v string, a []T) (T, error) {
		amb, ls, sub, wl, ang := stackArgs(a, 0)
		return StackLayerAbsorptance(pol(v), amb, ls, sub, wl, ang, layerIndex(v))
	}
	all := func(v string, a []T) (T, error) {
		amb, ls, sub, wl, ang := stackArgs(a, 0)
		out := make([]T, len(ls))
		e := StackLayerAbsorptances(pol(v), amb, ls, sub, wl, ang, out)
		if e != nil {
			return 0, e
		}
		j := layerIndex(v)
		want, _ := StackLayerAbsorptance(pol(v), amb, ls, sub, wl, ang, j)
		require(t, math.Float64bits(float64(out[j])) == math.Float64bits(float64(want)), "slice form is bit for bit the one-layer form")
		return out[j], nil
	}
	total += replay[T](t, "data/layer_abs", "stack_layer_absorptance", one).Rows
	total += replay[T](t, "data/layer_abs", "stack_layer_absorptances", all).Rows
	require(t, total == rows, "layer_abs row count")
}

func TestStackLayerAbsorptanceAndAbsorptancesReplay(t *testing.T) {
	stackLayerReplay[float64](t, 138)
	stackLayerReplay[float32](t, 134)
}

func stackProfileReplay[T Float](t *testing.T, rows int) {
	t.Helper()
	total := 0
	for name, f := range map[string]func(Polarization, T, []Layer[T], Complex[T], T, T, int, T) (T, error){"stack_flux_at": StackFluxAt[T], "stack_absorption_density": StackAbsorptionDensity[T]} {
		total += replay[T](t, "data/profile", name, func(v string, a []T) (T, error) {
			amb, ls, sub, wl, ang := stackArgs(a, 1)
			return f(pol(v), amb, ls, sub, wl, ang, layerIndex(v), a[len(a)-1])
		}).Rows
	}
	require(t, total == rows, "profile row count")
}

func TestStackFluxAtAbsorptionDensityReplay(t *testing.T) {
	stackProfileReplay[float64](t, 362)
	stackProfileReplay[float32](t, 346)
}

func TestStackReflectionErrorsNameTheInput(t *testing.T) {
	ok := []Layer[float64]{NewLayer(NewComplex(1.5, 0), 100)}
	sub := NewComplex(1.5, 0)
	bad := []struct {
		name string
		call func() error
	}{
		{"ambient", func() error { _, e := StackReflection(PolarizationS, 0, ok, sub, 600, 0); return e }},
		{"layers", func() error {
			_, e := StackReflection(PolarizationS, 1, []Layer[float64]{NewLayer(NewComplex(1.5, 0), -1)}, sub, 600, 0)
			return e
		}},
		{"substrate", func() error { _, e := StackReflection(PolarizationS, 1, ok, NewComplex(-1, 0), 600, 0); return e }},
		{"wavelength", func() error { _, e := StackReflection(PolarizationS, 1, ok, sub, 0, 0); return e }},
		{"angle", func() error { _, e := StackReflection(PolarizationS, 1, ok, sub, 600, math.Pi/2); return e }},
	}
	for _, c := range bad {
		var v *InvalidInputError
		require(t, errors.As(c.call(), &v) && v.Name == c.name, "input name "+c.name)
	}
}

func TestStackLayerAbsorptancesOutLengthAndLayerNumber(t *testing.T) {
	ls := []Layer[float64]{NewLayer(NewComplex(1.4, .1), 10)}
	sub := NewComplex(1.5, 0)
	for _, n := range []int{0, 2} {
		expectError(t, StackLayerAbsorptances(PolarizationS, 1, ls, sub, 500, 0, make([]float64, n)), "InvalidInput:out")
	}
	for _, j := range []int{1, -1} {
		_, e := StackLayerAbsorptance(PolarizationS, 1, ls, sub, 500, 0, j)
		expectError(t, e, "InvalidInput:layer")
	}
	require(t, StackLayerAbsorptances(PolarizationS, 1, nil, sub, 500, 0, nil) == nil, "empty stack")
}

func TestStackLayerAbsorptancesLosslessLayersGiveZero(t *testing.T) {
	ls := []Layer[float64]{NewLayer(NewComplex(1, 0), 100), NewLayer(NewComplex(2.4, 0), 57), NewLayer(NewComplex(1.38, 0), 99)}
	for _, p := range []Polarization{PolarizationS, PolarizationP} {
		for _, angle := range []float64{0, .5, 1.2} {
			out := []float64{1, 1, 1}
			if e := StackLayerAbsorptances(p, 1.5, ls, NewComplex(1.52, 0), 550, angle, out); e != nil {
				t.Fatal(e)
			}
			for _, a := range out {
				require(t, math.Abs(a) <= 1e-13, "lossless layer absorbs nothing")
			}
		}
	}
}

func TestStackFluxAtAbsorptionDensityConservation(t *testing.T) {
	ls := []Layer[float64]{NewLayer(NewComplex(1.46, 0), 80), NewLayer(NewComplex(.97, 1.87), 20)}
	sub := NewComplex(1.5, 0)
	for _, p := range []Polarization{PolarizationS, PolarizationP} {
		for j, l := range ls {
			d := l.Thickness
			flux := func(z float64) float64 { return must(StackFluxAt(p, 1, ls, sub, 550, .5, j, z)) }
			rho := func(z float64) float64 { return must(StackAbsorptionDensity(p, 1, ls, sub, 550, .5, j, z)) }
			a := must(StackLayerAbsorptance(p, 1, ls, sub, 550, .5, j))
			require(t, math.Abs(flux(0)-flux(d)-a) < 1e-14, "flux difference is A_j")
			sum := 0.0
			for i := 0; i <= 64; i++ {
				w := 4.0
				if i == 0 || i == 64 {
					w = 1
				} else if i%2 == 0 {
					w = 2
				}
				sum += rho(d*float64(i)/64) * w
			}
			require(t, math.Abs(sum*d/192-a) < 1e-8, "Simpson integral of the density is A_j")
			if j == 0 {
				r := must(StackReflectance(p, 1, ls, sub, 550, .5))
				require(t, math.Abs(rho(d/2)) < 1e-15 && math.Abs(flux(0)-(1-r)) < 1e-14, "lossless layer top flux is 1-R")
			}
		}
	}
	_, e := StackFluxAt(PolarizationS, 1, ls, sub, 550, .5, 0, 81)
	expectError(t, e, "InvalidInput:depth")
	_, e = StackAbsorptionDensity(PolarizationS, 1, ls, sub, 550, .5, 2, 1)
	expectError(t, e, "InvalidInput:layer")
}

func TestStackFluxAtAbsorptionDensityPrecisionAgreement(t *testing.T) {
	for _, p := range []Polarization{PolarizationS, PolarizationP} {
		a := []Layer[float32]{NewLayer(NewComplex[float32](1.7, .02), 100)}
		b := []Layer[float64]{NewLayer(NewComplex(1.7, .02), 100)}
		x := must(StackFluxAt(p, 1, a, NewComplex[float32](1.5, 0), 550, .5, 0, 33))
		y := must(StackFluxAt(p, 1, b, NewComplex(1.5, 0), 550, .5, 0, 33))
		require(t, math.Abs(float64(x)-y) < 1e-6, "flux f32 vs f64")
		x = must(StackAbsorptionDensity(p, 1, a, NewComplex[float32](1.5, 0), 550, .5, 0, 33))
		y = must(StackAbsorptionDensity(p, 1, b, NewComplex(1.5, 0), 550, .5, 0, 33))
		require(t, math.Abs(float64(x)-y) < 1e-9, "density f32 vs f64")
	}
}

func TestStackReflectionEmptySliceMatchesTheInterface(t *testing.T) {
	for _, c := range [][3]float64{{1, 1.5, 0}, {1, 1.5, .7}, {1.33, 1.8, .4}} {
		sub := NewComplex(c[1], 0)
		xi := c[0] * math.Sin(c[2])
		for _, p := range []Polarization{PolarizationS, PolarizationP} {
			r := must(StackReflection(p, c[0], nil, sub, 550, c[2]))
			f := must(FresnelReflection(p, ComplexReal(c[0]), sub, xi))
			require(t, math.Abs(r.Re-f.Re) <= 1e-14*math.Max(math.Abs(r.Re), math.Abs(f.Re)) && math.Abs(r.Im-f.Im) <= 1e-14*math.Max(math.Abs(r.Im), math.Abs(f.Im)), "reflection")
			rr := must(StackReflectance(p, c[0], nil, sub, 550, c[2]))
			ir := must(InterfaceReflectance(p, ComplexReal(c[0]), sub, xi))
			tr := must(StackTransmittance(p, c[0], nil, sub, 550, c[2]))
			it := must(InterfaceTransmittance(p, ComplexReal(c[0]), sub, xi))
			require(t, math.Abs(rr-ir) <= 1e-14 && math.Abs(tr-it) <= 1e-14, "power")
		}
	}
}

func TestStackReflectanceZeroThicknessDoesNotChangeReflectance(t *testing.T) {
	base := []Layer[float64]{NewLayer(NewComplex(1.7, 0), 80), NewLayer(NewComplex(1.45, .02), 40), NewLayer(NewComplex(2.1, 0), 25)}
	sub := NewComplex(1.52, 0)
	zero := NewLayer(NewComplex(1.9, .01), 0)
	for _, p := range []Polarization{PolarizationS, PolarizationP} {
		for _, angle := range []float64{0, .6} {
			want := must(StackReflectance(p, 1, base, sub, 500, angle))
			for at := 0; at <= len(base); at++ {
				ls := append(append(append([]Layer[float64]{}, base[:at]...), zero), base[at:]...)
				got := must(StackReflectance(p, 1, ls, sub, 500, angle))
				require(t, math.Abs(got-want) <= 1e-14, "zero thickness layer")
			}
		}
	}
}

func TestStackAbsorptanceLosslessStackConservesEnergy(t *testing.T) {
	idx := []float64{1.38, 1.46, 1.55, 1.7, 1.8, 1.9, 2.0, 2.05, 2.2, 2.3}
	thick := []float64{30, 45, 60, 20, 80, 50, 40, 70, 25, 55}
	ls := make([]Layer[float64], len(idx))
	for i := range ls {
		ls[i] = NewLayer(NewComplex(idx[i], 0), thick[i])
	}
	glass := NewComplex(1.52, 0)
	for _, p := range []Polarization{PolarizationS, PolarizationP} {
		for _, angle := range []float64{0, .5, 1.2} {
			r := must(StackReflectance(p, 1, ls, glass, 550, angle))
			tr := must(StackTransmittance(p, 1, ls, glass, 550, angle))
			a := must(StackAbsorptance(p, 1, ls, glass, 550, angle))
			require(t, math.Abs(a) <= 1e-13 && math.Abs(r+tr-1) <= 1e-13, "energy conservation")
		}
	}
}

func TestStackReflectanceQuarterWaveStackMatchesTheClosedForm(t *testing.T) {
	var ls []Layer[float64]
	for i := 0; i < 8; i++ {
		ls = append(ls, NewLayer(NewComplex(2.3, 0), 550/(4*2.3)), NewLayer(NewComplex(1.38, 0), 550/(4*1.38)))
	}
	y := math.Pow(2.3/1.38, 16) * 1.52
	want := math.Pow((1-y)/(1+y), 2)
	for _, p := range []Polarization{PolarizationS, PolarizationP} {
		got := must(StackReflectance(p, 1, ls, NewComplex(1.52, 0), 550, 0))
		require(t, math.Abs(got-want) <= 1e-12, "quarter-wave closed form")
	}
}

func TestStackReflectionNegativeThicknessNamesLayers(t *testing.T) {
	ls := []Layer[float64]{NewLayer(NewComplex(1.4, 0), 10), NewLayer(NewComplex(1.6, 0), -1)}
	sub := NewComplex(1.52, 0)
	_, e1 := StackReflection(PolarizationS, 1, ls, sub, 550, 0)
	_, e2 := StackTransmission(PolarizationP, 1, ls, sub, 550, .2)
	_, e3 := StackReflectance(PolarizationS, 1, ls, sub, 550, 0)
	_, e4 := StackTransmittance(PolarizationP, 1, ls, sub, 400, .4)
	_, e5 := StackAbsorptance(PolarizationS, 1.5, ls, sub, 500, .1)
	for _, e := range []error{e1, e2, e3, e4, e5} {
		expectError(t, e, "InvalidInput:layers")
	}
}

func TestStackReflectionPrecisionAgreement(t *testing.T) {
	l64 := []Layer[float64]{NewLayer(NewComplex(2.25, .5), 40), NewLayer(NewComplex(1.5, 0), 80)}
	l32 := []Layer[float32]{NewLayer(NewComplex[float32](2.25, .5), 40), NewLayer(NewComplex[float32](1.5, 0), 80)}
	s64, s32 := NewComplex(1.5, .25), NewComplex[float32](1.5, .25)
	agrees := func(got float32, want float64) {
		require(t, math.Abs(float64(got)/want-1) < 1e-5, "f32 agrees with f64")
	}
	for _, p := range []Polarization{PolarizationS, PolarizationP} {
		agrees(must(StackReflectance(p, 1, l32, s32, 500, .5)), must(StackReflectance(p, 1, l64, s64, 500, .5)))
		agrees(must(StackTransmittance(p, 1, l32, s32, 500, .5)), must(StackTransmittance(p, 1, l64, s64, 500, .5)))
		agrees(must(StackAbsorptance(p, 1, l32, s32, 500, .5)), must(StackAbsorptance(p, 1, l64, s64, 500, .5)))
		r32, r64 := must(StackReflection(p, 1, l32, s32, 500, .5)), must(StackReflection(p, 1, l64, s64, 500, .5))
		agrees(r32.Re, r64.Re)
		agrees(r32.Im, r64.Im)
		t32, t64 := must(StackTransmission(p, 1, l32, s32, 500, .5)), must(StackTransmission(p, 1, l64, s64, 500, .5))
		agrees(t32.Re, t64.Re)
		agrees(t32.Im, t64.Im)
	}
}
