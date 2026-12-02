package thinfilm

import (
	"errors"
	"math"
	"testing"

	"github.com/ricemath/ricemath-thinfilm-rust/go/internal/fixture"
)

func TestFilmReflectionTransmissionReflectanceTransmittanceReplay(t *testing.T) {
	filmReplay[float64](t)
	filmReplay[float32](t)
}

func filmCall[T Float](name, v string, a []T) (T, error) {
	p, f, s := pol(v), layer(a[1:]), fixtureComplex(a[4:])
	switch name {
	case "film_reflectance":
		return FilmReflectance(p, a[0], f, s, a[6], a[7])
	case "film_transmittance":
		return FilmTransmittance(p, a[0], f, s, a[6], a[7])
	case "film_reflection":
		z, e := FilmReflection(p, a[0], f, s, a[6], a[7])
		return part(v, z), e
	default:
		z, e := FilmTransmission(p, a[0], f, s, a[6], a[7])
		return part(v, z), e
	}
}

func filmReplay[T Float](t *testing.T) {
	for _, c := range []struct {
		name string
		rows int
	}{{"film_reflection", 473}, {"film_transmission", 425}, {"film_reflectance", 251}, {"film_transmittance", 227}} {
		r := replay[T](t, "fixtures/values", c.name, func(v string, a []T) (T, error) { return filmCall(c.name, v, a) })
		want := c.rows
		if is32[T]() && c.name == "film_transmittance" {
			want -= 24
		}
		require(t, r.Rows == want && r.ErrorRows == 29, "film replay counts")
	}
}

func TestFilmExtremumWavelengthPhaseThicknessThicknessFromFringesReplay(t *testing.T) {
	fringeReplay[float64](t)
	fringeReplay[float32](t)
}

func fringeCall[T Float](name, v string, a []T) (T, error) {
	switch name {
	case "film_extremum_wavelength":
		return FilmExtremumWavelength(a[0], a[1], a[2], a[3], a[4])
	case "film_thickness_from_fringes":
		return FilmThicknessFromFringes(a[0], a[1], a[2], a[3], a[4])
	case "film_phase_thickness":
		z, e := FilmPhaseThickness(a[0], layer(a[1:]), a[4], a[5])
		if v == "im" {
			return z.Im, e
		}
		return z.Re, e
	default:
		panic("unknown fringe function: " + name)
	}
}

func fringeReplay[T Float](t *testing.T) {
	suffix := ".tsv"
	if is32[T]() {
		suffix = "_f32.tsv"
	}
	table := must(fixture.Read("../tests/data/fringes" + suffix))
	reports := map[string]*replayReport{}
	for _, row := range table.Rows {
		name, v, a := row[0], row[1], args[T](row[2])
		y, e := fringeCall(name, v, a)
		if reports[name] == nil {
			reports[name] = &replayReport{}
		}
		r := reports[name]
		r.Rows++
		if row[3] != "-" {
			r.ErrorRows++
			if row[3] == "InvalidInput" {
				require(t, errors.Is(e, ErrInvalidInput), "fringe invalid kind")
			} else {
				expectError(t, e, row[3])
			}
			continue
		}
		col := func(c []string, key string) string { return c[table.Col(key)] }
		failures := replayValue(y, e, name, row, col, r, nil)
		for _, f := range failures {
			t.Error(f)
		}
		if name == "film_thickness_from_fringes" && row[8] != "-" {
			require(t, abs(num(row[8])-num(row[4])) <= 1e-9*abs(num(row[4])), "fringe search oracle")
		}
	}
	require(t, len(table.Rows) == 332 && len(reports) == 3, "fringe replay counts")
	for name, r := range reports {
		t.Logf("%s %T: %+v", name, *new(T), *r)
	}
}

func TestFilmReflectanceZeroThicknessAndEnergy(t *testing.T) {
	for _, p := range []Polarization{PolarizationS, PolarizationP} {
		for _, angle := range []float64{0, .3, .8, 1.3} {
			for _, s := range []Complex[float64]{ComplexReal(1.5), NewComplex(.97, 1.87)} {
				f := NewLayer(NewComplex(2.0, .2), 0)
				xi := math.Sin(angle)
				r := must(FilmReflectance(p, 1, f, s, 550, angle))
				tr := must(FilmTransmittance(p, 1, f, s, 550, angle))
				br := must(InterfaceReflectance(p, ComplexReal(1.0), s, xi))
				bt := must(InterfaceTransmittance(p, ComplexReal(1.0), s, xi))
				require(t, abs(r/br-1) < 1e-14 && abs(tr/bt-1) < 1e-14, "zero thickness")
			}
			f := NewLayer(ComplexReal(2.0), 123)
			s := ComplexReal(1.5)
			r := must(FilmReflectance(p, 1, f, s, 550, angle))
			tr := must(FilmTransmittance(p, 1, f, s, 550, angle))
			require(t, abs(r+tr-1) < 1e-14, "lossless energy")
		}
	}
}

func TestFilmReflectanceQuarterHalfWaveAndThickGold(t *testing.T) {
	for _, p := range []Polarization{PolarizationS, PolarizationP} {
		n := math.Sqrt(1.5)
		s := ComplexReal(1.5)
		f := NewLayer(ComplexReal(n), 550/(4*n))
		r := must(FilmReflectance(p, 1, f, s, 550, 0))
		require(t, r < 1e-28, "quarter wave")
		f.Thickness *= 2
		r = must(FilmReflectance(p, 1, f, s, 550, 0))
		br := must(InterfaceReflectance(p, ComplexReal(1.0), s, 0))
		require(t, abs(r/br-1) < 1e-14, "half wave")
		for _, angle := range []float64{0, .8, 1.3} {
			gold := NewComplex(.97, 1.87)
			f = NewLayer(gold, 1e5)
			r = must(FilmReflectance(p, 1, f, s, 550, angle))
			br = must(InterfaceReflectance(p, ComplexReal(1.0), gold, math.Sin(angle)))
			tr := must(FilmTransmittance(p, 1, f, s, 550, angle))
			require(t, isFinite(r) && abs(r/br-1) < 1e-14 && isFinite(tr) && abs(tr) < 0x1p-1022, "thick gold")
		}
	}
}

func TestFilmReflectionInvalidAndF32(t *testing.T) {
	for _, c := range []struct {
		d, a float64
		name string
	}{{-1, 0, "film"}, {1, 1.6, "angle"}} {
		_, e := FilmReflectance(PolarizationS, 1, NewLayer(ComplexReal(1.5), c.d), ComplexReal(1.5), 550, c.a)
		expectError(t, e, c.name)
	}
	for _, p := range []Polarization{PolarizationS, PolarizationP} {
		for _, angle := range []float32{0, .5, 1} {
			for _, name := range []string{"film_reflection", "film_transmission", "film_reflectance", "film_transmittance"} {
				variants := []string{p.String()}
				if name == "film_reflection" || name == "film_transmission" {
					variants = []string{p.String() + ".re", p.String() + ".im"}
				}
				for _, v := range variants {
					a := []float32{1, 2, .25, 100, 1.5, 0, 550, angle}
					b := make([]float64, len(a))
					for i, x := range a {
						b[i] = float64(x)
					}
					small := must(filmCall(name, v, a))
					large := must(filmCall(name, v, b))
					require(t, abs(float64(small)/large-1) < 1e-5, "film f32")
				}
			}
		}
	}
}

func TestFilmThicknessFromFringesRoundTripZeroSlopeAndPhase(t *testing.T) {
	_, e := FilmThicknessFromFringes(1.0, 1.5, .2, 500, 500)
	expectError(t, e, "wavelength_2")
	for _, c := range [][3]float64{{1.46, 500, 0}, {2, 2000, .5}, {2.4, 100, 1}} {
		n, d, angle := c[0], c[1], c[2]
		f := NewLayer(ComplexReal(n), d)
		for m := 1; m <= 6; m++ {
			l1 := must(FilmExtremumWavelength(1, n, d, angle, float64(m)))
			l2 := must(FilmExtremumWavelength(1, n, d, angle, float64(m+2)))
			back := must(FilmThicknessFromFringes(1, n, angle, l1, l2))
			require(t, abs(back/d-1) < 1e-12, "fringe round trip")
			r := func(l float64) float64 { return must(FilmReflectance(PolarizationS, 1, f, ComplexReal(1.5), l, angle)) }
			h := 1e-4 * l1
			diff := r(l1+h) - r(l1-h)
			curve := r(l1+h) + r(l1-h) - 2*r(l1)
			require(t, abs(diff) <= 1e-2*abs(curve)+1e-14, "zero slope")
			beta := must(FilmPhaseThickness(1, f, l1, angle))
			want := float64(m) * math.Pi / 2
			require(t, abs(beta.Re-want) < 1e-12*want && abs(beta.Im) < 1e-12, "phase")
		}
	}
}
