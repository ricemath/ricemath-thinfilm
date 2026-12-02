package thinfilm

import "testing"

func filmCall[T Float](name, v string, a []T) (T, error) {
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
	}
	p, f, s := pol(v), layer(a[1:]), fixtureComplex(a[4:])
	var z Complex[T]
	var e error
	switch name {
	case "film_reflectance":
		return FilmReflectance(p, a[0], f, s, a[6], a[7])
	case "film_transmittance":
		return FilmTransmittance(p, a[0], f, s, a[6], a[7])
	case "film_reflection":
		z, e = FilmReflection(p, a[0], f, s, a[6], a[7])
	case "film_transmission":
		z, e = FilmTransmission(p, a[0], f, s, a[6], a[7])
	default:
		panic(name)
	}
	return part(v, z), e
}
func TestFilmReflectionTransmissionReflectanceTransmittancePhaseThicknessExtremumWavelengthThicknessFromFringesReplay(t *testing.T) {
	filmReplay[float64](t)
	filmReplay[float32](t)
}
func filmReplay[T Float](t *testing.T) {
	for name, count := range map[string]int{"film_reflection": 473, "film_transmission": 425, "film_reflectance": 251, "film_transmittance": 227} {
		if is32[T]() && name == "film_transmittance" {
			count -= 24
		}
		r := replay[T](t, "fixtures/values", name, func(v string, a []T) (T, error) { return filmCall(name, v, a) })
		require(t, r.Rows == count && r.ErrorRows == 29, "film replay counts")
	}
	dataReplay[T](t, "fringes", filmCall[T], 332)
}
