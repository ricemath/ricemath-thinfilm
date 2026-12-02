package thinfilm

import "math"

func checkFilmAngle[T Float](angle T) error {
	if !isFinite(angle) || angle < 0 || angle >= T(math.Pi)*T(.5) {
		return &InvalidInputError{Name: "angle", Reason: "must be finite and in [0, pi/2)"}
	}
	return nil
}

func checkFilm[T Float](ambient T, film Layer[T]) error {
	return firstError(checkPositive("ambient", ambient), checkIndex("film", film.Index), checkNonNegative("film", film.Thickness))
}

func filmAmplitudes[T Float](p Polarization, ambient T, film Layer[T], substrate Complex[T], wavelength, angle T) (Complex[T], Complex[T], error) {
	if e := firstError(checkFilm(ambient, film), checkIndex("substrate", substrate), checkPositive("wavelength", wavelength), checkFilmAngle(angle)); e != nil {
		return Complex[T]{}, Complex[T]{}, e
	}
	xi := ambient * sin(angle)
	n0 := ComplexReal(ambient)
	r01, t01 := coefficients(p, n0, film.Index, xi)
	r12, t12 := coefficients(p, film.Index, substrate, xi)
	beta := qOf(film.Index, xi).Scale((T(math.Pi) * T(2)) * (film.Thickness / wavelength))
	e1 := beta.Cis()
	e2 := e1.Mul(e1)
	x := r12.Mul(e2)
	den := ComplexReal(T(1)).Add(r01.Mul(x))
	return r01.Add(x).Div(den), t01.Mul(t12).Mul(e1).Div(den), nil
}

// FilmReflection returns (r01+r12*exp(2i*beta))/(1+r01*r12*exp(2i*beta)), dimensionless. Thickness and wavelength share a length unit, angle is radians, indices are dimensionless.
// InvalidInputError names ambient, film, substrate, wavelength, or angle; NoValueError means nonfinite output.
func FilmReflection[T Float](polarization Polarization, ambient T, film Layer[T], substrate Complex[T], wavelength, angle T) (Complex[T], error) {
	r, _, e := filmAmplitudes(polarization, ambient, film, substrate, wavelength, angle)
	return checkedComplex(r, e)
}

// FilmTransmission returns t01*t12*exp(i*beta)/(1+r01*r12*exp(2i*beta)), dimensionless. Thickness and wavelength share a length unit, angle is radians, indices are dimensionless.
// InvalidInputError names ambient, film, substrate, wavelength, or angle; NoValueError means nonfinite output.
func FilmTransmission[T Float](polarization Polarization, ambient T, film Layer[T], substrate Complex[T], wavelength, angle T) (Complex[T], error) {
	_, t, e := filmAmplitudes(polarization, ambient, film, substrate, wavelength, angle)
	return checkedComplex(t, e)
}

// FilmReflectance returns |FilmReflection|², dimensionless. Thickness and wavelength share a length unit, angle is radians, indices are dimensionless.
// InvalidInputError names ambient, film, substrate, wavelength, or angle; NoValueError means nonfinite output.
func FilmReflectance[T Float](polarization Polarization, ambient T, film Layer[T], substrate Complex[T], wavelength, angle T) (T, error) {
	r, _, e := filmAmplitudes(polarization, ambient, film, substrate, wavelength, angle)
	return reflectedPower(r, e)
}

// FilmTransmittance returns |FilmTransmission|²*ft/f0, dimensionless, using normal energy flux. Thickness and wavelength share a length unit, angle is radians, indices are dimensionless.
// InvalidInputError names ambient, film, substrate, wavelength, or angle; NoValueError means no incident flux or nonfinite output.
func FilmTransmittance[T Float](polarization Polarization, ambient T, film Layer[T], substrate Complex[T], wavelength, angle T) (T, error) {
	_, t, e := filmAmplitudes(polarization, ambient, film, substrate, wavelength, angle)
	return powerTransmittance(polarization, t, ComplexReal(ambient), substrate, ambient*sin(angle), e)
}

// FilmPhaseThickness returns beta=2*pi*q*thickness/wavelength in radians. Thickness and wavelength share a length unit, angle is radians, indices are dimensionless.
// InvalidInputError names ambient, film, wavelength, or angle; NoValueError means nonfinite output.
func FilmPhaseThickness[T Float](ambient T, film Layer[T], wavelength, angle T) (Complex[T], error) {
	if e := firstError(checkFilm(ambient, film), checkPositive("wavelength", wavelength), checkFilmAngle(angle)); e != nil {
		return Complex[T]{}, e
	}
	return checkedComplex(qOf(film.Index, ambient*sin(angle)).Scale((T(math.Pi) * T(2)) * (film.Thickness / wavelength)))
}

func realQ[T Float](ambient, index, angle T) (T, error) {
	xi := ambient * sin(angle)
	diff := T(index*index) - T(xi*xi)
	if diff <= 0 {
		return 0, &NoValueError{Reason: "film index is not above the ambient sine"}
	}
	return checkedValue(sqrt(diff))
}

func checkFringe[T Float](ambient, index T) error {
	return firstError(checkPositive("ambient", ambient), checkPositive("film_index", index))
}

// FilmExtremumWavelength returns 4*thickness*sqrt(filmIndex²-(ambient*sin(angle))²)/order, in the thickness length unit. Angle is radians; indices and integer order>=1 are dimensionless.
// InvalidInputError names ambient, film_index, thickness, angle, or order; NoValueError means no propagating film wave or nonfinite output.
func FilmExtremumWavelength[T Float](ambient, filmIndex, thickness, angle, order T) (T, error) {
	if e := firstError(checkFringe(ambient, filmIndex), checkPositive("thickness", thickness), checkFilmAngle(angle), checkPositive("order", order)); e != nil {
		return 0, e
	}
	if order < 1 || math.Floor(float64(order)) < float64(order) {
		return 0, &InvalidInputError{Name: "order", Reason: "must be a whole number >= 1"}
	}
	q, e := realQ(ambient, filmIndex, angle)
	if e != nil {
		return 0, e
	}
	return checkedValue(((T(2) * T(2)) * thickness * q) / order)
}

// FilmThicknessFromFringes returns wavelength1*wavelength2/(2*q*abs(wavelength1-wavelength2)), in the shared wavelength length unit. Indices are dimensionless; angle is radians.
// InvalidInputError names ambient, film_index, angle, wavelength_1, or wavelength_2; equal wavelengths name wavelength_2. NoValueError means no propagating film wave or nonfinite output.
func FilmThicknessFromFringes[T Float](ambient, filmIndex, angle, wavelength1, wavelength2 T) (T, error) {
	if e := firstError(checkFringe(ambient, filmIndex), checkFilmAngle(angle), checkPositive("wavelength_1", wavelength1), checkPositive("wavelength_2", wavelength2)); e != nil {
		return 0, e
	}
	gap := abs(wavelength1 - wavelength2)
	if gap <= 0 {
		return 0, &InvalidInputError{Name: "wavelength_2", Reason: "must differ from wavelength_1"}
	}
	q, e := realQ(ambient, filmIndex, angle)
	if e != nil {
		return 0, e
	}
	return checkedValue((wavelength1 * wavelength2) / ((T(2) * q) * gap))
}
