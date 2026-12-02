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
		r := replay[T](t, "data/inc_stack", name, func(v string, a []T) (T, error) { return incoherentCall(name, v, a) })
		require(t, r.Rows == 6 && r.ErrorRows == 2, "stack replay counts")
	}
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
