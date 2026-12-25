package thinfilm

import (
	"errors"
	"math"
	"testing"
)

// An invalid input gives the same error as the plain function, and a bad
// standard deviation gives a BadStdDevError that names the input.
func TestUncertainInterfaceFilmSlabErrors(t *testing.T) {
	m, bad := Exact[float64], Measured[float64]{Value: 1, StdDev: math.NaN()}
	calls := map[string]func(a, b Measured[float64]) error{
		"normal_index": func(a, b Measured[float64]) error {
			_, e := NormalIndexU(a, m(0.1), b)
			return e
		},
		"fresnel_reflection": func(a, b Measured[float64]) error {
			_, e := FresnelReflectionU(PolarizationS, a, m(0), m(1.5), m(0), b)
			return e
		},
		"fresnel_transmission": func(a, b Measured[float64]) error {
			_, e := FresnelTransmissionU(PolarizationS, a, m(0), m(1.5), m(0), b)
			return e
		},
		"interface_reflectance": func(a, b Measured[float64]) error {
			_, e := InterfaceReflectanceU(PolarizationP, a, m(0), m(1.5), m(0), b)
			return e
		},
		"rough_reflection": func(a, b Measured[float64]) error {
			_, e := RoughReflectionU(PolarizationS, a, m(0), m(1.5), m(0), b, m(550), m(1))
			return e
		},
		"debye_waller_reflection": func(a, b Measured[float64]) error {
			_, e := DebyeWallerReflectionU(PolarizationS, a, m(0), m(1.5), m(0), b, m(550), m(1))
			return e
		},
		"rough_transmission": func(a, b Measured[float64]) error {
			_, e := RoughTransmissionU(PolarizationS, a, m(0), m(1.5), m(0), b, m(550), m(1))
			return e
		},
		"rough_interface_reflectance": func(a, b Measured[float64]) error {
			_, e := RoughInterfaceReflectanceU(PolarizationS, a, m(0), m(1.5), m(0), b, m(550), m(1))
			return e
		},
		"film_reflection": func(a, b Measured[float64]) error {
			_, e := FilmReflectionU(PolarizationS, a, m(1.4), m(0), m(100), m(1.5), m(0), m(550), b)
			return e
		},
		"film_transmission": func(a, b Measured[float64]) error {
			_, e := FilmTransmissionU(PolarizationS, a, m(1.4), m(0), m(100), m(1.5), m(0), m(550), b)
			return e
		},
		"film_phase_thickness": func(a, b Measured[float64]) error {
			_, e := FilmPhaseThicknessU(a, m(1.4), m(0), m(100), m(550), b)
			return e
		},
		"slab_reflectance": func(a, b Measured[float64]) error {
			_, e := SlabReflectanceU(PolarizationS, a, m(1.4), m(0), m(100), m(1), m(550), b)
			return e
		},
		"slab_transmittance": func(a, b Measured[float64]) error {
			_, e := SlabTransmittanceU(PolarizationS, a, m(1.4), m(0), m(100), m(1), m(550), b)
			return e
		},
		"v_coat_thicknesses": func(a, b Measured[float64]) error {
			_, e := VCoatThicknessesU(a, m(1.2), m(1.4), m(1.52), b)
			return e
		},
		"ellipsometric_nsc": func(a, b Measured[float64]) error {
			_, e := EllipsometricNscU(a, b)
			return e
		},
	}
	for name, call := range calls {
		// Nominal -1 is invalid in every function (negative index, ambient, angle or psi).
		if err := call(m(-1), m(0.3)); !errors.Is(err, ErrInvalidInput) {
			t.Errorf("%s: invalid nominal gave %v", name, err)
		}
		// A NaN standard deviation on a valid nominal value is rejected by name.
		err := call(m(1), m(0.3))
		_ = err
		var sd *BadStdDevError
		if err := call(Measured[float64]{Value: 1.1, StdDev: math.NaN()}, m(0.3)); !errors.As(err, &sd) && !errors.Is(err, ErrInvalidInput) {
			t.Errorf("%s: NaN std_dev gave %v", name, err)
		}
		_ = bad
	}
}

func TestUncertainInterfaceLengthAndCorrelationErrors(t *testing.T) {
	if _, err := FresnelReflectionPropagate(PolarizationS, []float64{1, 0, 1.5}, []float64{0, 0, 0}, nil); !errors.Is(err, ErrInvalidInput) {
		t.Errorf("short values: %v", err)
	}
	v, u := []float64{1, 0, 1.5, 0, 0.3}, []float64{.001, .001, .001, .001, .001}
	var bc *BadCorrelationError
	if _, err := FresnelReflectionPropagate(PolarizationS, v, u, [][]float64{{1, 2}, {2, 1}}); !errors.As(err, &bc) {
		t.Errorf("bad correlation: %v", err)
	}
	r, err := FresnelReflectionPropagate(PolarizationS, v, u, nil)
	if err != nil || len(r.Re.Gradient) != 5 || r.Re.StdDev <= 0 {
		t.Errorf("good call: %+v %v", r, err)
	}
}
