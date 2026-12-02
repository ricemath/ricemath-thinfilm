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
			require(t, math.Abs(rr-ir) <= 1e-14, "power")
		}
	}
}
