package thinfilm

import (
	"errors"
	"math"
	"testing"
)

func incoherentCall[T Float](name, v string, a []T) (T, error) {
	switch name {
	case "internal_transmittance":
		return InternalTransmittance(layer(a), a[3], a[4])
	case "cascade_reflectance":
		return CascadeReflectance(a[0], a[1], a[2], a[3], a[4], a[5])
	case "cascade_transmittance":
		return CascadeTransmittance(a[0], a[1], a[2], a[3], a[4])
	case "slab_reflectance":
		return SlabReflectance(pol(v), a[0], layer(a[1:]), a[4], a[5], a[6])
	case "slab_transmittance":
		return SlabTransmittance(pol(v), a[0], layer(a[1:]), a[4], a[5], a[6])
	default:
		n := len(a)
		f := map[string]func(Polarization, T, []Layer[T], T, T, T) (T, error){"incoherent_stack_reflectance": IncoherentStackReflectance[T], "incoherent_stack_transmittance": IncoherentStackTransmittance[T], "incoherent_stack_absorptance": IncoherentStackAbsorptance[T]}[name]
		return f(pol(v), a[0], layers(a[1:n-3]), a[n-3], a[n-2], a[n-1])
	}
}

func TestInternalTransmittanceCascadeReflectanceCascadeTransmittanceSlabIncoherentStackReflectanceIncoherentStackTransmittanceIncoherentStackAbsorptanceReplay(t *testing.T) {
	incoherentReplay[float64](t)
	incoherentReplay[float32](t)
}

func incoherentReplay[T Float](t *testing.T) {
	for _, c := range []struct {
		name       string
		rows, errs int
	}{
		{"internal_transmittance", 75, 17}, {"cascade_reflectance", 27, 19}, {"cascade_transmittance", 24, 16}, {"slab_reflectance", 121, 25}, {"slab_transmittance", 121, 25},
	} {
		if is32[T]() && c.name == "slab_transmittance" {
			c.rows -= 24
		}
		r := replay[T](t, "fixtures/values", c.name, func(v string, a []T) (T, error) { return incoherentCall(c.name, v, a) })
		require(t, r.Rows == c.rows && r.ErrorRows == c.errs, "incoherent replay counts")
	}
	for _, name := range []string{"incoherent_stack_reflectance", "incoherent_stack_transmittance", "incoherent_stack_absorptance"} {
		r := replay[T](t, "data/inc_stack", name, func(v string, a []T) (T, error) {
			got, e := incoherentCall[T](name, v, a)
			var sum T
			for _, other := range []string{"incoherent_stack_reflectance", "incoherent_stack_transmittance", "incoherent_stack_absorptance"} {
				x, err := incoherentCall[T](other, v, a)
				if e != nil {
					require(t, sameIncoherentError(e, err), "stack error agreement")
				} else {
					require(t, err == nil, "stack result")
					sum += x
				}
			}
			if e == nil {
				require(t, abs(sum-1) <= 8*epsilon[T](), "stack energy sum")
			}
			return got, e
		})
		require(t, r.Rows == 6 && r.ErrorRows == 2, "stack replay counts")
	}
}

func sameIncoherentError(a, b error) bool {
	var x, y *InvalidInputError
	return errors.As(a, &x) && errors.As(b, &y) && x.Name == y.Name
}

func TestInternalTransmittanceLosslessAndAbsorptionGrows(t *testing.T) {
	for _, c := range [][3]float64{{0, 0, 500}, {1000, .5, 550}} {
		a := must(InternalTransmittance(NewLayer(NewComplex(1.5, 0.0), c[0]), c[1], c[2]))
		require(t, closeTo(a, 1.0, 0), "lossless attenuation")
	}
	require(t, closeTo(must(InternalTransmittance(NewLayer(NewComplex(float32(1.5), 0), 250), .25, 500)), float32(1), 0), "lossless f32")
	thin := must(InternalTransmittance(NewLayer(NewComplex(1.5, .25), 10), 0, 500))
	thick := must(InternalTransmittance(NewLayer(NewComplex(1.5, .25), 1000), 0, 500))
	require(t, thick < thin && thin < 1, "absorption grows")
	_, e := CascadeReflectance(1.5, .5, .25, .25, .25, .5)
	expectError(t, e, "front_reflectance")
}

func TestSlabLosslessConservesEnergyAndThickAbsorber(t *testing.T) {
	for _, p := range []Polarization{PolarizationS, PolarizationP} {
		for _, angle := range []float64{0, .5, 1, 1.25} {
			slab := NewLayer(NewComplex(1.5, 0.0), 1000)
			r := must(SlabReflectance(p, 1, slab, 1, 550, angle))
			tr := must(SlabTransmittance(p, 1, slab, 1, 550, angle))
			require(t, math.Abs(r+tr-1) < 1e-14, "lossless slab energy")
		}
		slab := NewLayer(NewComplex(1.5, 1.0), 1e6)
		front := must(InterfaceReflectance(p, ComplexReal(1.0), slab.Index, math.Sin(.5)))
		r := must(SlabReflectance(p, 1, slab, 1, 550, .5))
		tr := must(SlabTransmittance(p, 1, slab, 1, 550, .5))
		require(t, math.Abs(r-front) < 1e-14 && closeTo(tr, 0.0, 0), "opaque slab front interface")
	}
}

func TestSlabEqualsCascadeOfInterfaces(t *testing.T) {
	slab := NewLayer(NewComplex(1.5, .125), 200)
	xi := math.Sin(.5)
	for _, p := range []Polarization{PolarizationS, PolarizationP} {
		n0, ne := ComplexReal(1.0), ComplexReal(1.25)
		rf := must(InterfaceReflectance(p, n0, slab.Index, xi))
		tf := must(InterfaceTransmittance(p, n0, slab.Index, xi))
		rfb := must(InterfaceReflectance(p, slab.Index, n0, xi))
		tfb := must(InterfaceTransmittance(p, slab.Index, n0, xi))
		rb := must(InterfaceReflectance(p, slab.Index, ne, xi))
		tb := must(InterfaceTransmittance(p, slab.Index, ne, xi))
		a := must(InternalTransmittance(slab, xi, 500))
		cr := must(CascadeReflectance(rf, tf, rfb, tfb, rb, a))
		ct := must(CascadeTransmittance(tf, rfb, rb, tb, a))
		r := must(SlabReflectance(p, 1, slab, 1.25, 500, .5))
		tr := must(SlabTransmittance(p, 1, slab, 1.25, 500, .5))
		require(t, math.Abs(r-cr) <= 1e-14*math.Abs(cr) && math.Abs(tr-ct) <= 1e-14*math.Abs(ct), "slab cascade")
	}
}

func TestIncoherentStackSlabAndLosslessProperties(t *testing.T) {
	for _, p := range []Polarization{PolarizationS, PolarizationP} {
		for _, angle := range []float64{0, .5, 1.2} {
			for _, k := range []float64{0, 1e-6, .044} {
				slab := NewLayer(NewComplex(1.5, k), 3e6)
				r := must(IncoherentStackReflectance(p, 1, []Layer[float64]{slab}, 1.3, 550, angle))
				tr := must(IncoherentStackTransmittance(p, 1, []Layer[float64]{slab}, 1.3, 550, angle))
				sr := must(SlabReflectance(p, 1, slab, 1.3, 550, angle))
				st := must(SlabTransmittance(p, 1, slab, 1.3, 550, angle))
				require(t, math.Abs(r-sr) <= 1e-14*math.Abs(sr) && math.Abs(tr-st) <= 1e-14*math.Abs(st), "one-layer stack")
			}
			glass := NewLayer(NewComplex(1.5, 0.0), 3e6)
			air := NewLayer(NewComplex(1.0, 0.0), 2e6)
			for _, f := range []func(Polarization, float64, []Layer[float64], float64, float64, float64) (float64, error){IncoherentStackReflectance[float64], IncoherentStackTransmittance[float64], IncoherentStackAbsorptance[float64]} {
				a := must(f(p, 1, []Layer[float64]{glass, air, glass}, 1.3, 550, angle))
				b := must(f(p, 1, []Layer[float64]{air, glass, glass, air, glass}, 1.3, 550, angle))
				require(t, math.Abs(a-b) < 1e-14, "matched lossless layers")
			}
			a := must(IncoherentStackAbsorptance(p, 1, []Layer[float64]{glass, air, glass}, 1.3, 550, angle))
			require(t, math.Abs(a) < 1e-14, "lossless stack absorption")
		}
	}
}

func incoherentPrecisionValues[T Float]() []T {
	slab := NewLayer(NewComplex(T(1.5), T(.125)), 40)
	return []T{
		must(InternalTransmittance(NewLayer(NewComplex(T(1.5), T(.25)), 80), .5, 500)),
		must(CascadeReflectance(T(.25), .5, .125, .5, .25, .5)), must(CascadeTransmittance(T(.5), .125, .25, .5, .5)),
		must(SlabReflectance(PolarizationS, 1, slab, 1.5, 500, .5)), must(SlabTransmittance(PolarizationP, 1, slab, 1.5, 500, .5)),
	}
}

func TestIncoherentF32AgreesWithF64(t *testing.T) {
	a, b := incoherentPrecisionValues[float64](), incoherentPrecisionValues[float32]()
	for i := range a {
		require(t, math.Abs(float64(b[i])/a[i]-1) < 1e-5, "f32 incoherent agreement")
	}
}

func TestInternalTransmittanceInvalidInputsAndPrecedence(t *testing.T) {
	internalInvalidInputs[float64](t)
	internalInvalidInputs[float32](t)
}

func internalInvalidInputs[T Float](t *testing.T) {
	nan, inf := T(math.NaN()), T(math.Inf(1))
	for _, c := range []struct {
		n, k, d, xi, w T
		name           string
	}{
		{-1, 0, 1, 0, 500, "layer"},
		{nan, 0, 1, 0, 500, "layer"},
		{1.5, -1, 1, 0, 500, "layer"},
		{1.5, inf, 1, 0, 500, "layer"},
		{1.5, 0, -1, 0, 500, "layer"},
		{1.5, 0, nan, 0, 500, "layer"},
		{1.5, 0, 1, -1, 500, "tangential_index"},
		{1.5, 0, 1, inf, 500, "tangential_index"},
		{1.5, 0, 1, 0, 0, "wavelength"},
		{1.5, 0, 1, 0, nan, "wavelength"},
		{-1, -1, -1, -1, 0, "layer"},
		{1.5, 0, 1, -1, 0, "tangential_index"},
	} {
		_, e := InternalTransmittance(NewLayer(NewComplex(c.n, c.k), c.d), c.xi, c.w)
		var invalid *InvalidInputError
		require(t, errors.As(e, &invalid) && invalid.Name == c.name, "internal error type and input name")
	}
}
