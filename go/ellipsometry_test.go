package thinfilm

import (
	"errors"
	"math"
	"regexp"
	"strings"
	"testing"

	"ricemath.com/thinfilm/internal/fixture"
)

func ellipsometryValuesReplay[T Float](t *testing.T) {
	t.Helper()
	r := replay[T](t, "fixtures/values", "ellipsometric_angles", func(v string, a []T) (T, error) {
		z, e := EllipsometricAngles(fixtureComplex(a), fixtureComplex(a[2:]))
		return element(v, z[:]), e
	})
	errorRows := 6
	if is32[T]() {
		errorRows = 8
	}
	require(t, r.Rows == 30 && r.ErrorRows == errorRows, "ellipsometric_angles row counts")
	r = replay[T](t, "fixtures/values", "pseudo_dielectric", func(v string, a []T) (T, error) {
		z, e := PseudoDielectric(fixtureComplex(a), fixtureComplex(a[2:]), a[4], a[5])
		return part(v, z), e
	})
	require(t, r.Rows == 55 && r.ErrorRows == 7, "pseudo_dielectric row counts")
}

func TestEllipsometricAnglesPseudoDielectricReplay(t *testing.T) {
	ellipsometryValuesReplay[float64](t)
	ellipsometryValuesReplay[float32](t)
}

func ellips2Call[T Float](name string, a []T) ([]T, error) {
	switch name {
	case "stack_ellipsometric_angles":
		amb, ls, sub, wl, ang := stackArgs(a, 0)
		z, e := StackEllipsometricAngles(amb, ls, sub, wl, ang)
		return z[:], e
	case "ellipsometric_nsc":
		z, e := EllipsometricNsc(a[0], a[1])
		return z[:], e
	case "rho_from_angles":
		z, e := RhoFromAngles(a[0], a[1])
		return []T{z.Re, z.Im}, e
	case "pseudo_dielectric_from_angles":
		z, e := PseudoDielectricFromAngles(a[0], a[1], a[2], a[3])
		return []T{z.Re, z.Im}, e
	default:
		panic("unknown fixture function: " + name)
	}
}

func ellips2Replay[T Float](t *testing.T) {
	t.Helper()
	path := "tests/data/ellips2.tsv"
	if is32[T]() {
		path = "tests/data/ellips2_f32.tsv"
	}
	table := must(fixture.ReadFS(repoDir(t, "tests/data"), strings.TrimPrefix(path, "tests/data/")))
	r := replayReport{}
	for _, row := range table.Rows {
		r.Rows++
		name := row[table.Col("function")]
		got, e := ellips2Call(name, args[T](row[table.Col("args")]))
		want := row[table.Col("error")]
		if want != "-" {
			r.ErrorRows++
			expectError(t, e, want)
			continue
		}
		if e != nil {
			t.Errorf("%s: %v", name, e)
			continue
		}
		outs, xs := args[float64](row[table.Col("o")]), args[float64](row[table.Col("x")])
		require(t, len(got) == len(outs) && len(got) == len(xs), name+" vector lengths")
		for i, y := range got {
			col := func(c []string, key string) string {
				value := c[table.Col(key)]
				if key == "o" || key == "x" {
					return strings.Split(value, ";")[i]
				}
				return value
			}
			for _, failure := range replayValue(y, nil, name+" "+row[table.Col("args")], row, col, &r, nil) {
				t.Error(failure)
			}
			require(t, within(math.Abs(xs[i]-outs[i]), 1e-6*math.Max(num(col(row, "scale")), 1)), name+" independent X agreement")
		}
	}
	t.Logf("%s %T: %+v", path, *new(T), r)
	require(t, r.Rows == 25 && r.ErrorRows == 7, "ellips2 row counts")
}

func TestStackEllipsometricAnglesEllipsometricNscRhoFromAnglesPseudoDielectricFromAnglesGeneratedReferences(t *testing.T) {
	ellips2Replay[float64](t)
	ellips2Replay[float32](t)
	ellips2Properties[float64](t)
	ellips2Properties[float32](t)
}

func ellips2Properties[T Float](t *testing.T) {
	t.Helper()
	tol := T(256) * epsilon[T]()
	for _, psi := range []T{.1, .7, 1.5} {
		for _, delta := range []T{-T(math.Pi), -1, 0, 1, T(math.Pi)} {
			z := must(EllipsometricNsc(psi, delta))
			require(t, abs(T(T(z[0]*z[0])+T(z[1]*z[1]))+T(z[2]*z[2])-1) <= tol, "NCS normalization")
			a := must(EllipsometricAngles(must(RhoFromAngles(psi, delta)), ComplexReal(T(1))))
			require(t, abs(a[0]-psi) <= tol && abs(sin(a[1]-delta)) <= tol && cos(a[1]-delta) > 0, "rho angle round trip modulo 2 pi")
		}
	}
	for _, ambient := range []T{1, 1.3} {
		for _, sub := range []Complex[T]{NewComplex(T(3.88), T(.02)), NewComplex(T(.18), T(3.4))} {
			angle := T(1.2)
			xi := T(ambient * sin(angle))
			rp := must(FresnelReflection(PolarizationP, ComplexReal(ambient), sub, xi))
			rs := must(FresnelReflection(PolarizationS, ComplexReal(ambient), sub, xi))
			want := must(EllipsometricAngles(rp, rs))
			got := must(StackEllipsometricAngles(ambient, nil, sub, T(633), angle))
			require(t, abs(got[0]-want[0]) <= tol && abs(got[1]-want[1]) <= tol, "bare stack angles")
			dielectric := must(PseudoDielectricFromAngles(got[0], got[1], ambient, angle))
			require(t, dielectric.Sub(sub.Mul(sub)).Abs() <= tol*sub.Mul(sub).Abs(), "angle dielectric equals N squared")
		}
	}
}

func TestEllipsometricAnglesEqualCoefficientsGivePsiOfPiOver4AndDelta0(t *testing.T) {
	for _, z := range []Complex[float64]{NewComplex(.5, -.25), NewComplex(-.5, .25), NewComplex(0.0, .75), NewComplex(-1.0, 0), NewComplex(2.0, -1)} {
		a := must(EllipsometricAngles(z, z))
		require(t, math.Abs(a[0]-math.Pi/4) <= 1e-15 && math.Abs(a[1]) <= 1e-15, "equal coefficients")
	}
}

func TestEllipsometricAnglesACommonComplexFactorLeavesTheAnglesUnchanged(t *testing.T) {
	rp, rs := NewComplex(.25, -.5), NewComplex(-.75, .25)
	want := must(EllipsometricAngles(rp, rs))
	for _, factor := range []Complex[float64]{NewComplex(2.0, 0), NewComplex(.5, -.5), NewComplex(-1.25, .75), NewComplex(0.0, 3)} {
		got := must(EllipsometricAngles(rp.Mul(factor), rs.Mul(factor)))
		require(t, math.Abs(got[0]-want[0]) <= 1e-14 && math.Abs(got[1]-want[1]) <= 1e-14, "common factor")
	}
}

func TestPseudoDielectricBareSubstrateIsNSquared(t *testing.T) {
	for _, sub := range []Complex[float64]{NewComplex(4.15, .044), NewComplex(1.5, 0), NewComplex(.97, 1.87)} {
		for _, angle := range []float64{math.Pi / 6, math.Pi / 4, math.Pi / 3} {
			rp := must(FresnelReflection(PolarizationP, ComplexReal(1.0), sub, math.Sin(angle)))
			rs := must(FresnelReflection(PolarizationS, ComplexReal(1.0), sub, math.Sin(angle)))
			got := must(PseudoDielectric(rp, rs, 1, angle))
			want := sub.Mul(sub)
			require(t, got.Sub(want).Abs()/want.Abs() <= 1e-12, "bare substrate dielectric")
		}
	}
}

func TestEllipsometricAnglesPseudoDielectricZeroReflectionAndAZeroAngle(t *testing.T) {
	_, e := EllipsometricAngles(NewComplex(0.0, 0), NewComplex(.5, .25))
	expectError(t, e, "NoValue")
	_, e = PseudoDielectric(NewComplex(.25, 0), NewComplex(-.5, .25), 1, 0)
	expectError(t, e, "InvalidInput:angle")
}

func TestEllipsometricAnglesPseudoDielectricF32AgreesWithF64(t *testing.T) {
	rp, rs := NewComplex(.25, .5), NewComplex(-.75, .25)
	rp32, rs32 := NewComplex(float32(.25), .5), NewComplex(float32(-.75), .25)
	a64, a32 := must(EllipsometricAngles(rp, rs)), must(EllipsometricAngles(rp32, rs32))
	for i, want := range a64 {
		require(t, math.Abs(float64(a32[i])/want-1) < 1e-5, "float32 angles")
	}
	z64, z32 := must(PseudoDielectric(rp, rs, 1.5, .5)), must(PseudoDielectric(rp32, rs32, 1.5, .5))
	require(t, math.Abs(float64(z32.Re)/z64.Re-1) < 1e-5 && math.Abs(float64(z32.Im)/z64.Im-1) < 1e-5, "float32 dielectric")
}

func TestEllipsometricAnglesErrorNamesAndPrecedence(t *testing.T) {
	good := NewComplex(.5, .25)
	for _, bad := range []Complex[float64]{NewComplex(math.NaN(), 0), NewComplex(0.0, math.Inf(1)), NewComplex(math.Inf(-1), math.NaN())} {
		for i, rp := range []Complex[float64]{bad, good} {
			_, e := EllipsometricAngles(rp, bad)
			var invalid *InvalidInputError
			require(t, errors.As(e, &invalid) && invalid.Name == []string{"r_p", "r_s"}[i], "first invalid coefficient")
		}
	}
}

// pendingGo lists the Rust functions for numbers with an uncertainty (the _u and _propagate
// forms) that Go does not have yet. The Go row for uncertain numbers empties this list.
var pendingGo = []string{
	"bragg_bandwidth_propagate",
	"bragg_bandwidth_u",
	"bragg_reflectance_propagate",
	"bragg_reflectance_u",
	"brewster_angle_propagate",
	"brewster_angle_u",
	"cascade_reflectance_propagate",
	"cascade_reflectance_u",
	"cascade_transmittance_propagate",
	"cascade_transmittance_u",
	"critical_angle_propagate",
	"critical_angle_u",
	"debye_waller_reflection_propagate",
	"debye_waller_reflection_u",
	"ellipsometric_angles_propagate",
	"ellipsometric_angles_u",
	"ellipsometric_nsc_propagate",
	"ellipsometric_nsc_u",
	"film_extremum_wavelength_propagate",
	"film_extremum_wavelength_u",
	"film_phase_thickness_propagate",
	"film_phase_thickness_u",
	"film_thickness_from_fringes_propagate",
	"film_thickness_from_fringes_u",
	"fresnel_reflection_propagate",
	"fresnel_reflection_u",
	"fresnel_transmission_propagate",
	"fresnel_transmission_u",
	"ideal_ar_index_propagate",
	"ideal_ar_index_u",
	"interface_reflectance_propagate",
	"interface_reflectance_u",
	"interface_transmittance_propagate",
	"interface_transmittance_u",
	"internal_transmittance_propagate",
	"internal_transmittance_u",
	"normal_index_propagate",
	"normal_index_u",
	"penetration_depth_propagate",
	"penetration_depth_u",
	"pseudo_dielectric_from_angles_propagate",
	"pseudo_dielectric_from_angles_u",
	"pseudo_dielectric_propagate",
	"pseudo_dielectric_u",
	"quarter_wave_ar_reflectance_propagate",
	"quarter_wave_ar_reflectance_u",
	"quarter_wave_thickness_propagate",
	"quarter_wave_thickness_u",
	"refraction_angle_propagate",
	"refraction_angle_u",
	"rho_from_angles_propagate",
	"rho_from_angles_u",
	"rough_interface_reflectance_propagate",
	"rough_interface_reflectance_u",
	"rough_reflection_propagate",
	"rough_reflection_u",
	"rough_transmission_propagate",
	"rough_transmission_u",
	"slab_reflectance_propagate",
	"slab_reflectance_u",
	"slab_transmittance_propagate",
	"slab_transmittance_u",
	"tir_phase_difference_propagate",
	"tir_phase_difference_u",
	"tir_phase_shifts_propagate",
	"tir_phase_shifts_u",
	"v_coat_thicknesses_propagate",
	"v_coat_thicknesses_u",
}

func TestEveryRustFunctionHasAGoFunction(t *testing.T) {
	ports := map[string]any{
		"brewster_angle":                 BrewsterAngle[float64],
		"critical_angle":                 CriticalAngle[float64],
		"refraction_angle":               RefractionAngle[float64],
		"tir_phase_shifts":               TirPhaseShifts[float64],
		"tir_phase_difference":           TirPhaseDifference[float64],
		"penetration_depth":              PenetrationDepth[float64],
		"tristimulus":                    Tristimulus[float64],
		"chromaticity":                   Chromaticity[float64],
		"cielab":                         Cielab[float64],
		"xyz_from_cielab":                XyzFromCielab[float64],
		"cielch":                         Cielch[float64],
		"delta_e76":                      DeltaE76[float64],
		"delta_e2000":                    DeltaE2000[float64],
		"ellipsometric_angles":           EllipsometricAngles[float64],
		"pseudo_dielectric":              PseudoDielectric[float64],
		"stack_ellipsometric_angles":     StackEllipsometricAngles[float64],
		"rho_from_angles":                RhoFromAngles[float64],
		"ellipsometric_nsc":              EllipsometricNsc[float64],
		"pseudo_dielectric_from_angles":  PseudoDielectricFromAngles[float64],
		"film_reflection":                FilmReflection[float64],
		"film_transmission":              FilmTransmission[float64],
		"film_reflectance":               FilmReflectance[float64],
		"film_transmittance":             FilmTransmittance[float64],
		"film_phase_thickness":           FilmPhaseThickness[float64],
		"film_extremum_wavelength":       FilmExtremumWavelength[float64],
		"film_thickness_from_fringes":    FilmThicknessFromFringes[float64],
		"internal_transmittance":         InternalTransmittance[float64],
		"cascade_reflectance":            CascadeReflectance[float64],
		"cascade_transmittance":          CascadeTransmittance[float64],
		"slab_reflectance":               SlabReflectance[float64],
		"slab_transmittance":             SlabTransmittance[float64],
		"incoherent_stack_reflectance":   IncoherentStackReflectance[float64],
		"incoherent_stack_transmittance": IncoherentStackTransmittance[float64],
		"incoherent_stack_absorptance":   IncoherentStackAbsorptance[float64],
		"normal_index":                   NormalIndex[float64],
		"fresnel_reflection":             FresnelReflection[float64],
		"fresnel_transmission":           FresnelTransmission[float64],
		"interface_reflectance":          InterfaceReflectance[float64],
		"interface_transmittance":        InterfaceTransmittance[float64],
		"rough_reflection":               RoughReflection[float64],
		"debye_waller_reflection":        DebyeWallerReflection[float64],
		"rough_transmission":             RoughTransmission[float64],
		"rough_interface_reflectance":    RoughInterfaceReflectance[float64],
		"quarter_wave_thickness":         QuarterWaveThickness[float64],
		"bragg_reflectance":              BraggReflectance[float64],
		"ideal_ar_index":                 IdealArIndex[float64],
		"quarter_wave_ar_reflectance":    QuarterWaveArReflectance[float64],
		"v_coat_thicknesses":             VCoatThicknesses[float64],
		"bragg_bandwidth":                BraggBandwidth[float64],
		"stack_reflection":               StackReflection[float64],
		"stack_transmission":             StackTransmission[float64],
		"stack_reflectance":              StackReflectance[float64],
		"stack_transmittance":            StackTransmittance[float64],
		"stack_absorptance":              StackAbsorptance[float64],
		"stack_layer_absorptance":        StackLayerAbsorptance[float64],
		"stack_layer_absorptances":       StackLayerAbsorptances[float64],
		"stack_flux_at":                  StackFluxAt[float64],
		"stack_absorption_density":       StackAbsorptionDensity[float64],
	}
	checkGoPorts(t, ports)
}

func checkGoPorts(t *testing.T, ports map[string]any) {
	t.Helper()
	require(t, len(ports) == 58, "58 public Rust functions")
	names := map[string]bool{}
	pattern := regexp.MustCompile(`(?m)^pub fn ([a-z0-9_]+)`)
	pending := map[string]bool{}
	for _, name := range pendingGo {
		pending[name] = true
	}
	for _, module := range []string{"angles", "color", "ellipsometry", "film", "incoherent", "interface", "quarterwave", "stack", "uncertain/angles", "uncertain/film", "uncertain/interface", "uncertain/optics"} {
		source := repoFile(t, "src/"+module+".rs")
		sourceText := strings.SplitN(string(source), "#[cfg(test)]", 2)[0]
		for _, match := range pattern.FindAllStringSubmatch(sourceText, -1) {
			name := match[1]
			names[name] = true
			if f, ok := ports[name]; (!ok || f == nil) && !pending[name] {
				t.Errorf("Rust function %s has no Go port", name)
			}
		}
	}
	for name := range ports {
		if !names[name] {
			t.Errorf("Go port map has no Rust function %s", name)
		}
	}
	for name := range pending {
		if _, ok := ports[name]; ok {
			t.Errorf("pendingGo lists %s, which has a Go port", name)
		}
		if !names[name] {
			t.Errorf("pendingGo lists %s, which is no longer in Rust", name)
		}
	}
}
