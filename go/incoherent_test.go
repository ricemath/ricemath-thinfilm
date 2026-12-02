package thinfilm

import (
	"errors"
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

func TestInternalTransmittanceInvalidInputsAndPrecedence(t *testing.T) {
	internalInvalidInputs[float64](t)
	internalInvalidInputs[float32](t)
}

func internalInvalidInputs[T Float](t *testing.T) {
	for _, c := range []struct {
		n, k, d, xi, w T
		name           string
	}{
		{-1, -1, -1, -1, 0, "layer"},
		{1.5, 0, -1, -1, 0, "layer"},
		{1.5, 0, 1, -1, 0, "tangential_index"},
		{1.5, 0, 1, 0, 0, "wavelength"},
	} {
		_, e := InternalTransmittance(NewLayer(NewComplex(c.n, c.k), c.d), c.xi, c.w)
		var invalid *InvalidInputError
		require(t, errors.As(e, &invalid) && invalid.Name == c.name, "internal error type and input name")
	}
}
