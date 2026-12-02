//go:build cgo

package thinfilmcgo

import (
	"errors"
	"math"
	"reflect"
	"strings"
	"sync"
	"testing"

	thinfilm "github.com/ricemath/ricemath-thinfilm-rust/go"
	"github.com/ricemath/ricemath-thinfilm-rust/go/internal/fixture"
)

var calls = map[string][4]any{
	"normal_index":            {thinfilm.NormalIndex[float64], NormalIndex, thinfilm.NormalIndex[float32], NormalIndexF32},
	"fresnel_reflection":      {thinfilm.FresnelReflection[float64], FresnelReflection, thinfilm.FresnelReflection[float32], FresnelReflectionF32},
	"fresnel_transmission":    {thinfilm.FresnelTransmission[float64], FresnelTransmission, thinfilm.FresnelTransmission[float32], FresnelTransmissionF32},
	"interface_reflectance":   {thinfilm.InterfaceReflectance[float64], InterfaceReflectance, thinfilm.InterfaceReflectance[float32], InterfaceReflectanceF32},
	"interface_transmittance": {thinfilm.InterfaceTransmittance[float64], InterfaceTransmittance, thinfilm.InterfaceTransmittance[float32], InterfaceTransmittanceF32},
	"brewster_angle":          {thinfilm.BrewsterAngle[float64], BrewsterAngle, thinfilm.BrewsterAngle[float32], BrewsterAngleF32},
	"critical_angle":          {thinfilm.CriticalAngle[float64], CriticalAngle, thinfilm.CriticalAngle[float32], CriticalAngleF32},
	"refraction_angle":        {thinfilm.RefractionAngle[float64], RefractionAngle, thinfilm.RefractionAngle[float32], RefractionAngleF32},
	"film_reflection":         {thinfilm.FilmReflection[float64], FilmReflection, thinfilm.FilmReflection[float32], FilmReflectionF32},
	"film_transmission":       {thinfilm.FilmTransmission[float64], FilmTransmission, thinfilm.FilmTransmission[float32], FilmTransmissionF32},
	"film_reflectance":        {thinfilm.FilmReflectance[float64], FilmReflectance, thinfilm.FilmReflectance[float32], FilmReflectanceF32},
	"film_transmittance":      {thinfilm.FilmTransmittance[float64], FilmTransmittance, thinfilm.FilmTransmittance[float32], FilmTransmittanceF32},
	"internal_transmittance":  {thinfilm.InternalTransmittance[float64], InternalTransmittance, thinfilm.InternalTransmittance[float32], InternalTransmittanceF32},
	"cascade_reflectance":     {thinfilm.CascadeReflectance[float64], CascadeReflectance, thinfilm.CascadeReflectance[float32], CascadeReflectanceF32},
	"cascade_transmittance":   {thinfilm.CascadeTransmittance[float64], CascadeTransmittance, thinfilm.CascadeTransmittance[float32], CascadeTransmittanceF32},
	"slab_reflectance":        {thinfilm.SlabReflectance[float64], SlabReflectance, thinfilm.SlabReflectance[float32], SlabReflectanceF32},
	"slab_transmittance":      {thinfilm.SlabTransmittance[float64], SlabTransmittance, thinfilm.SlabTransmittance[float32], SlabTransmittanceF32},
	"pseudo_dielectric":       {thinfilm.PseudoDielectric[float64], PseudoDielectric, thinfilm.PseudoDielectric[float32], PseudoDielectricF32},
	"quarter_wave_thickness":  {thinfilm.QuarterWaveThickness[float64], QuarterWaveThickness, thinfilm.QuarterWaveThickness[float32], QuarterWaveThicknessF32},
	"bragg_reflectance":       {thinfilm.BraggReflectance[float64], BraggReflectance, thinfilm.BraggReflectance[float32], BraggReflectanceF32},
	"bragg_bandwidth":         {thinfilm.BraggBandwidth[float64], BraggBandwidth, thinfilm.BraggBandwidth[float32], BraggBandwidthF32},
	"ellipsometric_angles":    {thinfilm.EllipsometricAngles[float64], EllipsometricAngles, thinfilm.EllipsometricAngles[float32], EllipsometricAnglesF32},
	"chromaticity":            {thinfilm.Chromaticity[float64], Chromaticity, thinfilm.Chromaticity[float32], ChromaticityF32},
	"cielab":                  {thinfilm.Cielab[float64], Cielab, thinfilm.Cielab[float32], CielabF32},
	"stack_reflection":        {thinfilm.StackReflection[float64], StackReflection, thinfilm.StackReflection[float32], StackReflectionF32},
	"stack_transmission":      {thinfilm.StackTransmission[float64], StackTransmission, thinfilm.StackTransmission[float32], StackTransmissionF32},
	"stack_reflectance":       {thinfilm.StackReflectance[float64], StackReflectance, thinfilm.StackReflectance[float32], StackReflectanceF32},
	"stack_transmittance":     {thinfilm.StackTransmittance[float64], StackTransmittance, thinfilm.StackTransmittance[float32], StackTransmittanceF32},
	"stack_absorptance":       {thinfilm.StackAbsorptance[float64], StackAbsorptance, thinfilm.StackAbsorptance[float32], StackAbsorptanceF32},
	"tristimulus":             {thinfilm.Tristimulus[float64], Tristimulus, thinfilm.Tristimulus[float32], TristimulusF32},
}

func number(s string) float64 {
	v, ok, err := fixture.Float(s)
	if err != nil || !ok {
		panic("invalid fixture number: " + s)
	}
	return v
}

// unpack reconstructs typed arguments from the oracle's flattened numeric inputs.
func unpack(typ reflect.Type, a *[]float64) reflect.Value {
	v := reflect.New(typ).Elem()
	if typ.Kind() == reflect.Struct {
		for i := 0; i < typ.NumField(); i++ {
			v.Field(i).Set(unpack(typ.Field(i).Type, a))
		}
	} else if typ.Kind() == reflect.Array {
		for i := 0; i < typ.Len(); i++ {
			v.Index(i).Set(unpack(typ.Elem(), a))
		}
	} else if typ.Kind() == reflect.Uint32 {
		v.SetUint(uint64((*a)[0]))
		*a = (*a)[1:]
	} else {
		v.SetFloat((*a)[0])
		*a = (*a)[1:]
	}
	return v
}

func arguments(f any, variant string, a []float64) []reflect.Value {
	typ := reflect.TypeOf(f)
	result := make([]reflect.Value, typ.NumIn())
	spectrumLength := len(a) / 4
	for i := range result {
		arg := typ.In(i)
		switch {
		case arg == reflect.TypeFor[thinfilm.Polarization]():
			p := thinfilm.PolarizationS
			if strings.HasPrefix(variant, "p") {
				p = thinfilm.PolarizationP
			}
			result[i] = reflect.ValueOf(p)
		case arg.Kind() == reflect.Slice:
			n := spectrumLength
			if arg.Elem().Kind() == reflect.Struct {
				n = (len(a) - 4) / 3
			}
			v := reflect.MakeSlice(arg, n, n)
			for j := 0; j < n; j++ {
				v.Index(j).Set(unpack(arg.Elem(), &a))
			}
			result[i] = v
		default:
			result[i] = unpack(arg, &a)
		}
	}
	if len(a) != 0 {
		panic("unused fixture arguments")
	}
	return result
}

func evaluate(f any, variant string, a []float64) (float64, error) {
	r := reflect.ValueOf(f).Call(arguments(f, variant, a))
	if !r[1].IsNil() {
		err, ok := r[1].Interface().(error)
		if !ok {
			panic("non-error result")
		}
		return 0, err
	}
	v := r[0]
	if v.Kind() == reflect.Struct {
		i := 0
		if strings.HasSuffix(variant, "im") {
			i = 1
		}
		v = v.Field(i)
	}
	if v.Kind() == reflect.Array {
		i := map[string]int{"psi": 0, "delta": 1, "x": 0, "y": 1, "z": 2, "l": 0, "a": 1, "b": 2}[variant]
		v = v.Index(i)
	}
	return v.Float(), nil
}

func errorName(err error) string {
	if err == nil {
		return "-"
	}
	var invalid *thinfilm.InvalidInputError
	if errors.As(err, &invalid) {
		return "InvalidInput:" + invalid.Name
	}
	var noValue *thinfilm.NoValueError
	if errors.As(err, &noValue) {
		return "NoValue"
	}
	return err.Error()
}

func TestFixtureAgreement(t *testing.T) {
	for precision, path := range []string{"values.tsv", "values_f32.tsv"} {
		table, err := fixture.Read("../../tests/fixtures/" + path)
		if err != nil {
			t.Fatal(err)
		}
		equal, values := 0, 0
		seen := make(map[string]int)
		for _, row := range table.Rows {
			col := func(name string) string { return row[table.Col(name)] }
			name, variant := col("function"), col("variant")
			pair, ok := calls[name]
			if !ok {
				t.Fatalf("unwrapped fixture function %s", name)
			}
			seen[name]++
			a, err := fixture.Floats(col("args"), ";")
			if err != nil {
				t.Fatal(err)
			}
			goValue, goErr := evaluate(pair[2*precision], variant, a)
			cValue, cErr := evaluate(pair[2*precision+1], variant, a)
			if errorName(goErr) != col("error") || errorName(cErr) != col("error") {
				t.Errorf("%s %s %s: Go %v, cgo %v, want %s", path, name, variant, goErr, cErr, col("error"))
				continue
			}
			if goErr != nil {
				continue
			}
			eps := 0x1p-52
			if precision == 1 {
				eps = 0x1p-23
			}
			oracle := number(col("o"))
			bound := number(col("k")) * eps * number(col("scale"))
			if !(math.Abs(goValue-oracle) <= bound && math.Abs(cValue-oracle) <= bound && math.Abs(goValue-cValue) <= 2*bound) {
				t.Errorf("%s %s %s: Go %.17g cgo %.17g oracle %.17g bound %g", path, name, variant, goValue, cValue, oracle, bound)
			}
			values++
			if math.Float64bits(goValue) == math.Float64bits(cValue) {
				equal++
			}
		}
		if len(seen) != len(calls) {
			t.Errorf("covered %d of %d functions", len(seen), len(calls))
		}
		t.Logf("%s: equal bits %d/%d value rows", path, equal, values)
	}
}

func TestConcurrentCallDetails(t *testing.T) {
	var wg sync.WaitGroup
	for worker := 0; worker < 8; worker++ {
		wg.Add(1)
		go func() {
			defer wg.Done()
			for i := 0; i < 100; i++ {
				a, b := float64(worker+1), float64(i+1)
				if worker%3 == 0 {
					a = -a
				}
				if worker%3 == 1 {
					b = -b
				}
				want, wantErr := thinfilm.BrewsterAngle(a, b)
				got, err := BrewsterAngle(a, b)
				if errorName(err) != errorName(wantErr) || (err == nil && math.Abs(got-want) > 1e-15) {
					t.Errorf("worker %d: %g %v, want %g %v", worker, got, err, want, wantErr)
				}
				_, err = CriticalAngle(a, b)
				_, wantErr = thinfilm.CriticalAngle(a, b)
				if errorName(err) != errorName(wantErr) {
					t.Errorf("worker %d: %v, want %v", worker, err, wantErr)
				}
			}
		}()
	}
	wg.Wait()
}

func benchmarkArgs(b *testing.B, name string) []float64 {
	b.Helper()
	table, err := fixture.Read("../../tests/fixtures/values.tsv")
	if err != nil {
		b.Fatal(err)
	}
	for _, row := range table.Rows {
		if row[table.Col("function")] == name && row[table.Col("error")] == "-" {
			a, err := fixture.Floats(row[table.Col("args")], ";")
			if err != nil {
				b.Fatal(err)
			}
			return a
		}
	}
	b.Fatal("no good fixture row")
	return nil
}

var (
	scalarSink float64
	pairSink   [2]float64
	errorSink  error
)

func BenchmarkBrewsterAngleGo(b *testing.B) {
	a := benchmarkArgs(b, "brewster_angle")
	b.ResetTimer()
	for i := 0; i < b.N; i++ {
		scalarSink, errorSink = thinfilm.BrewsterAngle(a[0], a[1])
	}
}

func BenchmarkBrewsterAngleCgo(b *testing.B) {
	a := benchmarkArgs(b, "brewster_angle")
	b.ResetTimer()
	for i := 0; i < b.N; i++ {
		scalarSink, errorSink = BrewsterAngle(a[0], a[1])
	}
}

func BenchmarkEllipsometricAnglesGo(b *testing.B) {
	a := benchmarkArgs(b, "ellipsometric_angles")
	rp, rs := thinfilm.NewComplex(a[0], a[1]), thinfilm.NewComplex(a[2], a[3])
	b.ResetTimer()
	for i := 0; i < b.N; i++ {
		pairSink, errorSink = thinfilm.EllipsometricAngles(rp, rs)
	}
}

func BenchmarkEllipsometricAnglesCgo(b *testing.B) {
	a := benchmarkArgs(b, "ellipsometric_angles")
	rp, rs := thinfilm.NewComplex(a[0], a[1]), thinfilm.NewComplex(a[2], a[3])
	b.ResetTimer()
	for i := 0; i < b.N; i++ {
		pairSink, errorSink = EllipsometricAngles(rp, rs)
	}
}

func TestBoundaryInputs(t *testing.T) {
	for _, p := range []thinfilm.Polarization{-1, 2, thinfilm.Polarization(int64(1) << 32)} {
		_, err := InterfaceReflectance(p, thinfilm.ComplexReal(1.0), thinfilm.ComplexReal(1.5), 0)
		_, want := thinfilm.InterfaceReflectance(p, thinfilm.ComplexReal(1.0), thinfilm.ComplexReal(1.5), 0)
		if errorName(err) != errorName(want) {
			t.Errorf("polarization %d: %v, want %v", p, err, want)
		}
	}
	for _, weights := range [][][]float64{{nil, nil, nil, nil}, {{math.NaN()}, nil, nil, nil}, {{1}, nil, {1}, {1}}, {{1}, {1}, {1}, {1, 2}}, {{1}, {math.Inf(1)}, {1}, {1}}} {
		_, err := Tristimulus(weights[0], weights[1], weights[2], weights[3])
		_, want := thinfilm.Tristimulus(weights[0], weights[1], weights[2], weights[3])
		if errorName(err) != errorName(want) {
			t.Errorf("weights: %v, want %v", err, want)
		}
	}
	_, err := StackReflectance(thinfilm.PolarizationS, 1, nil, thinfilm.ComplexReal(1.5), 500, 0)
	if err != nil {
		t.Fatal(err)
	}
	_, err = StackReflectance(thinfilm.PolarizationS, 1, make([]thinfilm.Layer[float64], 65), thinfilm.ComplexReal(1.5), 500, 0)
	if errorName(err) != "InvalidInput:layers" {
		t.Errorf("layer limit: %v", err)
	}
}
