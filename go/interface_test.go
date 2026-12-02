package thinfilm

import (
	"errors"
	"math"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-thinfilm-rust/go/internal/fixture"
)

func interfaceCall[T Float](name, v string, a []T) (T, error) {
	if name == "normal_index" {
		z, e := NormalIndex(fixtureComplex(a), a[2])
		return part(v, z), e
	}
	p, ni, nt, xi := pol(v), fixtureComplex(a), fixtureComplex(a[2:]), a[4]
	if name == "rough_interface_reflectance" {
		return RoughInterfaceReflectance(p, ni, nt, xi, a[5], a[6])
	}
	if strings.Contains(name, "rough") || name == "debye_waller_reflection" {
		f := map[string]func(Polarization, Complex[T], Complex[T], T, T, T) (Complex[T], error){
			"rough_reflection": RoughReflection[T], "debye_waller_reflection": DebyeWallerReflection[T], "rough_transmission": RoughTransmission[T],
		}[name]
		z, e := f(p, ni, nt, xi, a[5], a[6])
		return part(v, z), e
	}
	if f := map[string]func(Polarization, Complex[T], Complex[T], T) (T, error){"interface_reflectance": InterfaceReflectance[T], "interface_transmittance": InterfaceTransmittance[T]}[name]; f != nil {
		return f(p, ni, nt, xi)
	}
	f := map[string]func(Polarization, Complex[T], Complex[T], T) (Complex[T], error){"fresnel_reflection": FresnelReflection[T], "fresnel_transmission": FresnelTransmission[T]}[name]
	z, e := f(p, ni, nt, xi)
	return part(v, z), e
}

// dataReplay adapts vector oracle columns to the existing scalar O/X validator.
func dataReplay[T Float](t *testing.T, path string, call func(string, string, []T) (T, error), count int) {
	suffix := ".tsv"
	if is32[T]() {
		suffix = "_f32.tsv"
	}
	table := must(fixture.Read("../tests/data/" + path + suffix))
	reports := map[string]*replayReport{}
	for _, row := range table.Rows {
		name, v, a := row[0], row[1], args[T](row[2])
		if reports[name] == nil {
			reports[name] = &replayReport{}
		}
		r := reports[name]
		r.Rows++
		parts := []string{"re"}
		if path == "rough" && name != "rough_interface_reflectance" {
			parts = append(parts, "im")
		}
		for i, component := range parts {
			variant := v
			if path == "rough" {
				variant += "." + component
			}
			y, e := call(name, variant, a)
			if row[3] != "-" {
				r.ErrorRows++
				if row[3] == "InvalidInput" {
					require(t, errors.Is(e, ErrInvalidInput), "invalid kind")
				} else {
					expectError(t, e, row[3])
				}
				break
			}
			col := func(c []string, key string) string {
				value := c[table.Col(key)]
				if path == "rough" && (key == "o" || key == "x") {
					return strings.Split(value, ";")[i]
				}
				return value
			}
			for _, failure := range replayValue(y, e, name+" "+variant+" "+row[2], row, col, r, nil) {
				t.Error(failure)
			}
		}
	}
	require(t, len(table.Rows) == count, "data replay row count")
	for name, r := range reports {
		t.Logf("%s %s %T: %+v", path, name, *new(T), *r)
	}
}

func TestInterfaceDebyeWallerReflectionReplay(t *testing.T) {
	interfaceReplay[float64](t)
	interfaceReplay[float32](t)
}

func interfaceReplay[T Float](t *testing.T) {
	for name, count := range map[string]int{"normal_index": 90, "fresnel_reflection": 269, "fresnel_transmission": 269, "interface_reflectance": 143, "interface_transmittance": 143} {
		r := replay[T](t, "fixtures/values", name, func(v string, a []T) (T, error) { return interfaceCall(name, v, a) })
		require(t, r.Rows == count, "interface replay count")
	}
	dataReplay[T](t, "rough", interfaceCall[T], 352)
}

func TestNormalIndexErrorOrder(t *testing.T) {
	for i, a := range [][3]float64{{0, -1, -1}, {1, -1, math.NaN()}, {1, 0, -1}, {math.Inf(1), 0, 0}, {math.MaxFloat64, 0, 0}} {
		_, e := NormalIndex(NewComplex(a[0], a[1]), a[2])
		expectError(t, e, []string{"index", "index", "tangential_index", "index", "NoValue"}[i])
	}
}
