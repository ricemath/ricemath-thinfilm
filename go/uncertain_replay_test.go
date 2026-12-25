package thinfilm

import (
	"io/fs"
	"math"
	"strconv"
	"strings"
	"testing"
)

// replayFn runs one reference function and returns the result chosen by component.
type replayFn func(v, u []float64, r [][]float64, component int, pol Polarization) (Result[float64], error)

func single(f func(v, u []float64, r [][]float64) (Result[float64], error)) replayFn {
	return func(v, u []float64, r [][]float64, _ int, _ Polarization) (Result[float64], error) {
		return f(v, u, r)
	}
}

// cplx picks the real part (component 0) or imaginary part (component 1) of a complex result.
func cplx(f func(p Polarization, v, u []float64, r [][]float64) (ComplexResult[float64], error)) replayFn {
	return func(v, u []float64, r [][]float64, c int, p Polarization) (Result[float64], error) {
		x, err := f(p, v, u, r)
		if c == 1 {
			return x.Im, err
		}
		return x.Re, err
	}
}

func realP(f func(p Polarization, v, u []float64, r [][]float64) (Result[float64], error)) replayFn {
	return func(v, u []float64, r [][]float64, _ int, p Polarization) (Result[float64], error) {
		return f(p, v, u, r)
	}
}

func replayTable() map[string]replayFn {
	return map[string]replayFn{
		"brewster_angle":              single(BrewsterAnglePropagate[float64]),
		"critical_angle":              single(CriticalAnglePropagate[float64]),
		"refraction_angle":            single(RefractionAnglePropagate[float64]),
		"tir_phase_difference":        single(TirPhaseDifferencePropagate[float64]),
		"penetration_depth":           single(PenetrationDepthPropagate[float64]),
		"cascade_reflectance":         single(CascadeReflectancePropagate[float64]),
		"cascade_transmittance":       single(CascadeTransmittancePropagate[float64]),
		"film_thickness_from_fringes": single(FilmThicknessFromFringesPropagate[float64]),
		"quarter_wave_thickness":      single(QuarterWaveThicknessPropagate[float64]),
		"ideal_ar_index":              single(IdealArIndexPropagate[float64]),
		"quarter_wave_ar_reflectance": single(QuarterWaveArReflectancePropagate[float64]),
		"bragg_bandwidth":             single(BraggBandwidthPropagate[float64]),
		"normal_index": cplx(func(_ Polarization, v, u []float64, r [][]float64) (ComplexResult[float64], error) {
			return NormalIndexPropagate(v, u, r)
		}),
		"fresnel_reflection":          cplx(FresnelReflectionPropagate[float64]),
		"fresnel_transmission":        cplx(FresnelTransmissionPropagate[float64]),
		"rough_reflection":            cplx(RoughReflectionPropagate[float64]),
		"debye_waller_reflection":     cplx(DebyeWallerReflectionPropagate[float64]),
		"rough_transmission":          cplx(RoughTransmissionPropagate[float64]),
		"interface_reflectance":       realP(InterfaceReflectancePropagate[float64]),
		"rough_interface_reflectance": realP(RoughInterfaceReflectancePropagate[float64]),
		"v_coat_thicknesses": func(v, u []float64, r [][]float64, c int, _ Polarization) (Result[float64], error) {
			x, err := VCoatThicknessesPropagate(v, u, r)
			return x[c], err
		},
		"ellipsometric_nsc": func(v, u []float64, r [][]float64, c int, _ Polarization) (Result[float64], error) {
			x, err := EllipsometricNscPropagate(v, u, r)
			return x[c], err
		},
		"film_reflection":   cplx(FilmReflectionPropagate[float64]),
		"film_transmission": cplx(FilmTransmissionPropagate[float64]),
		"film_phase_thickness": cplx(func(_ Polarization, v, u []float64, r [][]float64) (ComplexResult[float64], error) {
			return FilmPhaseThicknessPropagate(v, u, r)
		}),
		"slab_reflectance":   realP(SlabReflectancePropagate[float64]),
		"slab_transmittance": realP(SlabTransmittancePropagate[float64]),
		"tir_phase_shifts": func(v, u []float64, r [][]float64, c int, _ Polarization) (Result[float64], error) {
			x, err := TirPhaseShiftsPropagate(v, u, r)
			return x[c], err
		},
		"film_extremum_wavelength": func(v, u []float64, r [][]float64, _ int, _ Polarization) (Result[float64], error) {
			return FilmExtremumWavelengthPropagate(v, u, 4, r)
		},
		"bragg_reflectance": func(v, u []float64, r [][]float64, _ int, _ Polarization) (Result[float64], error) {
			return BraggReflectancePropagate(4, v, u, r)
		},
	}
}

func replayFloats(t *testing.T, s string) []float64 {
	t.Helper()
	parts := strings.Split(s, ";")
	out := make([]float64, len(parts))
	for i, p := range parts {
		v, err := strconv.ParseFloat(p, 64)
		if err != nil {
			t.Fatalf("bad number %q: %v", p, err)
		}
		out[i] = v
	}
	return out
}

func replayCorrelation(n int, rho float64) [][]float64 {
	r := make([][]float64, n)
	for i := range r {
		r[i] = make([]float64, n)
		for j := range r[i] {
			r[i][j] = rho
		}
		r[i][i] = 1
	}
	return r
}

func replayClose(got, want float64) bool {
	return math.Abs(got-want) <= 1e-9*math.Max(math.Abs(want), 1e-20)
}

// TestUncertainReferenceReplay replays the rows of tests/data/uncertain_reference.tsv
// for the functions that the Go port has. It reads the original table directly.
func TestUncertainReferenceReplay(t *testing.T) {
	data, err := fs.ReadFile(repoDir(t, "tests/data"), "uncertain_reference.tsv")
	if err != nil {
		t.Fatal(err)
	}
	table := replayTable()
	seen := map[string]int{}
	skipped := map[string]bool{}
	for _, line := range strings.Split(strings.TrimSpace(string(data)), "\n") {
		if strings.HasPrefix(line, "#") {
			continue
		}
		f := strings.Split(line, "\t")
		if len(f) != 8 {
			t.Fatalf("reference columns: %q", line)
		}
		fn, ok := table[f[0]]
		if !ok {
			skipped[f[0]] = true
			continue
		}
		comp := must(strconv.Atoi(f[1]))
		v, u := replayFloats(t, f[3]), replayFloats(t, f[4])
		rho := replayFloats(t, f[5])[0]
		pol := PolarizationS
		if f[2] == "P" {
			pol = PolarizationP
		}
		got, err := fn(v, u, replayCorrelation(len(v), rho), comp, pol)
		if err != nil {
			t.Fatalf("%s: %v", f[0], err)
		}
		want := replayFloats(t, f[6])
		if len(got.Gradient) != len(want) {
			t.Fatalf("%s: gradient length %d, want %d", f[0], len(got.Gradient), len(want))
		}
		for i := range want {
			if !replayClose(got.Gradient[i], want[i]) {
				t.Errorf("%s: slope %d %g != %g", f[0], i, got.Gradient[i], want[i])
			}
		}
		if sd := replayFloats(t, f[7])[0]; !replayClose(got.StdDev, sd) {
			t.Errorf("%s: std_dev %g != %g", f[0], got.StdDev, sd)
		}
		seen[f[0]]++
	}
	for name := range table {
		if seen[name] == 0 {
			t.Errorf("%s: no reference row replayed", name)
		}
	}
	t.Logf("replayed %d functions; %d reference functions have no Go port yet", len(seen), len(skipped))
}
