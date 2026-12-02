package thinfilm

import "testing"

func filmCall[T Float](name, v string, a []T) (T, error) {
	if f := map[string]func(T, T, T, T, T) (T, error){"film_extremum_wavelength": FilmExtremumWavelength[T], "film_thickness_from_fringes": FilmThicknessFromFringes[T]}[name]; f != nil {
		return f(a[0], a[1], a[2], a[3], a[4])
	}
	if name == "film_phase_thickness" {
		z, e := FilmPhaseThickness(a[0], layer(a[1:]), a[4], a[5])
		if v == "im" {
			return z.Im, e
		}
		return z.Re, e
	}
	p, f, s := pol(v), layer(a[1:]), fixtureComplex(a[4:])
	if call := map[string]func(Polarization, T, Layer[T], Complex[T], T, T) (T, error){"film_reflectance": FilmReflectance[T], "film_transmittance": FilmTransmittance[T]}[name]; call != nil {
		return call(p, a[0], f, s, a[6], a[7])
	}
	call := map[string]func(Polarization, T, Layer[T], Complex[T], T, T) (Complex[T], error){"film_reflection": FilmReflection[T], "film_transmission": FilmTransmission[T]}[name]
	z, e := call(p, a[0], f, s, a[6], a[7])
	return part(v, z), e
}

func TestFilmReflectionTransmissionReflectanceTransmittancePhaseThicknessExtremumWavelengthThicknessFromFringesReplay(t *testing.T) {
	filmReplay[float64](t)
	filmReplay[float32](t)
}

func filmReplay[T Float](t *testing.T) {
	_, e := FilmThicknessFromFringes(T(1), T(1.5), T(.2), T(500), T(500))
	expectError(t, e, "wavelength_2")
	for name, count := range map[string]int{"film_reflection": 473, "film_transmission": 425, "film_reflectance": 251, "film_transmittance": 227} {
		if is32[T]() && name == "film_transmittance" {
			count -= 24
		}
		r := replay[T](t, "fixtures/values", name, func(v string, a []T) (T, error) { return filmCall(name, v, a) })
		require(t, r.Rows == count && r.ErrorRows == 29, "film replay counts")
	}
	dataReplay[T](t, "fringes", filmCall[T], 332)
}
