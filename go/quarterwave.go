package thinfilm

import "math"

// QuarterWaveThickness returns wavelength/(4*sqrt((index-xi)*(index+xi))).
// Indices are dimensionless; thickness uses the wavelength length unit.
// InvalidInputError names index, wavelength, or tangential_index in order;
// NoValueError means no propagating wave or a nonfinite result.
func QuarterWaveThickness[T Float](index, wavelength, tangentialIndex T) (T, error) {
	if e := firstError(checkPositive("index", index), checkPositive("wavelength", wavelength), checkNonNegative("tangential_index", tangentialIndex)); e != nil {
		return 0, e
	}
	if tangentialIndex >= index {
		return 0, &NoValueError{Reason: "no propagating wave"}
	}
	c := sqrt((index - tangentialIndex) * (index + tangentialIndex))
	return checkedValue(wavelength / (c * (T(2) * T(2))))
}

// BraggReflectance returns tanh(pairs*ln(high/low)+ln(substrate/ambient)/2)^2,
// the dimensionless design-wavelength reflectance of a quarter-wave mirror.
// InvalidInputError names high, low, ambient, or substrate in order;
// NoValueError means a nonfinite result. All indices must be finite and positive.
func BraggReflectance[T Float](high, low T, pairs uint32, ambient, substrate T) (T, error) {
	if e := firstError(checkPositive("high", high), checkPositive("low", low), checkPositive("ambient", ambient), checkPositive("substrate", substrate)); e != nil {
		return 0, e
	}
	g := T(T(pairs)*ln(high/low)) + T(T(.5)*ln(substrate/ambient))
	r := tanh(g)
	return checkedValue(r * r)
}

// IdealArIndex returns sqrt(ambient)*sqrt(substrate), a dimensionless index.
// InvalidInputError names ambient or substrate for a nonpositive or nonfinite
// index; NoValueError means a nonfinite result.
func IdealArIndex[T Float](ambient, substrate T) (T, error) {
	if e := firstError(checkPositive("ambient", ambient), checkPositive("substrate", substrate)); e != nil {
		return 0, e
	}
	return checkedValue(sqrt(ambient) * sqrt(substrate))
}

// QuarterWaveArReflectance returns ((ambient*substrate-film^2)/
// (ambient*substrate+film^2))^2, dimensionless, using a scaled factored form.
// InvalidInputError names ambient, film, or substrate in order for nonpositive
// or nonfinite indices; NoValueError means a nonfinite result.
func QuarterWaveArReflectance[T Float](ambient, film, substrate T) (T, error) {
	if e := firstError(checkPositive("ambient", ambient), checkPositive("film", film), checkPositive("substrate", substrate)); e != nil {
		return 0, e
	}
	m := sqrt(ambient) * sqrt(substrate)
	h := hypot(m, film)
	r := ((m - film) / h) * ((m + film) / h)
	return checkedValue(r * r)
}

// VCoatThicknesses returns outer and inner thicknesses p/(2*pi*n)*wavelength,
// where the phases solve zero normal-incidence reflection in (0, pi/2].
// Indices are dimensionless; thicknesses use the wavelength length unit.
// InvalidInputError names ambient, outer, inner, substrate, or wavelength in
// order; NoValueError means no admissible phases or a nonfinite thickness.
func VCoatThicknesses[T Float](ambient, outer, inner, substrate, wavelength T) ([2]T, error) {
	if e := firstError(checkPositive("ambient", ambient), checkPositive("outer", outer), checkPositive("inner", inner), checkPositive("substrate", substrate), checkPositive("wavelength", wavelength)); e != nil {
		return [2]T{}, e
	}
	root0, rootS := sqrt(ambient), sqrt(substrate)
	m := root0 * rootS
	a, b, c := substrate-ambient, inner-m, m-outer
	e := T(outer*rootS) - T(inner*root0)
	sameBC := (b > 0 && c > 0) || (b < 0 && c < 0)
	oppositeAE := (a > 0 && e < 0) || (a < 0 && e > 0)
	if !sameBC || oppositeAE || abs(a) <= 0 {
		return [2]T{}, &NoValueError{Reason: "no solution with both phases in (0, pi/2]"}
	}
	sa := sqrt(abs(a))
	sb := sqrt(abs(b)) * sqrt(inner+m)
	sc := sqrt(abs(c)) * sqrt(m+outer)
	se := sqrt(abs(e)) * sqrt(T(outer*rootS)+T(inner*root0))
	twoPi := T(2) * T(math.Pi)
	p1 := atan2(outer*(sa*sb), se*sc)
	p2 := atan2(inner*(sa*sc), se*sb)
	d1, err := checkedValue(p1 / (twoPi * outer) * wavelength)
	if err != nil {
		return [2]T{}, err
	}
	d2, err := checkedValue(p2 / (twoPi * inner) * wavelength)
	if err != nil {
		return [2]T{}, err
	}
	return [2]T{d1, d2}, nil
}

// BraggBandwidth returns (4/pi)*atan2(abs(high-low),2*sqrt(high)*sqrt(low)),
// the dimensionless fractional stop-band width. InvalidInputError names high
// or low for nonpositive or nonfinite indices; NoValueError means nonfinite output.
func BraggBandwidth[T Float](high, low T) (T, error) {
	if e := firstError(checkPositive("high", high), checkPositive("low", low)); e != nil {
		return 0, e
	}
	return checkedValue(T(4/math.Pi) * atan2(abs(high-low), T(2)*(sqrt(high)*sqrt(low))))
}
