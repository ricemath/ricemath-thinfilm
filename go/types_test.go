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

func TestLayerFloatHelpers(t *testing.T) {
	type real32 float32
	if !is32[real32]() || is32[float64]() || math.Abs(float64(epsilon[float64]())-0x1p-52) > 0 {
		t.Fatal("precision")
	}
	for _, tc := range []struct{ got, want float64 }{
		{float64(fromF64[float32](0.1)), float64(float32(0.1))},
		{abs(-2.5), 2.5},
		{sqrt(4.0), 2},
		{cbrt(27.0), 3},
		{exp(0.0), 1},
		{ln(1.0), 0},
		{sin(0.0), 0},
		{cos(0.0), 1},
		{tanh(0.0), 0},
		{asin(1.0), math.Pi / 2},
		{atan2(1.0, 0.0), math.Pi / 2},
		{hypot(3.0, 4.0), 5},
		{fmin(math.NaN(), 2.0), 2},
		{fmax(math.NaN(), 2.0), 2},
		{fmin(1.0, 2.0), 1},
		{fmax(1.0, 2.0), 2},
	} {
		if math.Abs(tc.got-tc.want) > 4e-16 {
			t.Fatalf("got %g, want %g", tc.got, tc.want)
		}
	}
	if !isNaN(fmin(2.0, math.NaN())) || !isNaN(fmax(2.0, math.NaN())) || isSignNegative(abs(math.Copysign(0, -1))) {
		t.Fatal("NaN or zero flags")
	}
	if !isSignNegative(fmin(0.0, math.Copysign(0, -1))) || !isSignNegative(fmax(0.0, math.Copysign(0, -1))) {
		t.Fatal("equal values must return second argument")
	}
}
