package thinfilm

import (
	"errors"
	"math"
	"testing"
)

func TestLayerParts(t *testing.T) {
	l := NewLayer(NewComplex(1.38, 0.0), 99.6)
	if math.Float64bits(l.Thickness) != math.Float64bits(99.6) || l != NewLayer(NewComplex(1.38, 0.0), 99.6) {
		t.Fatal(l)
	}
	// Construction preserves inputs; validation belongs to optical callers.
	if !math.IsNaN(NewLayer(ComplexReal(0.0), math.NaN()).Thickness) {
		t.Fatal("constructor changed input")
	}
}

func TestPolarization(t *testing.T) {
	if PolarizationS == PolarizationP || PolarizationS.String() != "s" || PolarizationP.String() != "p" || Polarization(-1).String() != "unknown" {
		t.Fatal("polarization")
	}
}

func TestLayerChecks(t *testing.T) {
	for _, tc := range []struct {
		z      Complex[float64]
		reason string
	}{
		{NewComplex(math.NaN(), -1.0), "must be finite"},
		{NewComplex(0.0, math.NaN()), "must be greater than 0"},
		{NewComplex(1.0, math.Inf(1)), "must be finite"},
		{NewComplex(1.0, -1.0), "must be at least 0"},
	} {
		var invalid *InvalidInputError
		err := checkIndex("index", tc.z)
		if !errors.Is(err, ErrInvalidInput) || !errors.As(err, &invalid) || invalid.Name != "index" || invalid.Reason != tc.reason {
			t.Fatal(err)
		}
	}
	if checkIndex("index", NewComplex(1.0, math.Copysign(0, -1))) != nil || checkNonNegative("thickness", math.Copysign(0, -1)) != nil {
		t.Fatal("negative zero rejected")
	}
}
