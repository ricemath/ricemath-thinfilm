package thinfilm

import "math"

func checkIncoherentLayer[T Float](name string, layer Layer[T]) error {
	return firstError(checkIndex(name, layer.Index), checkNonNegative(name, layer.Thickness))
}

func checkIncoherentAngle[T Float](angle T) error {
	if e := checkFinite("angle", angle); e != nil {
		return e
	}
	if angle < 0 || angle >= T(math.Pi)*T(.5) {
		return &InvalidInputError{Name: "angle", Reason: "must be at least 0 and less than pi/2"}
	}
	return nil
}

func checkUnit[T Float](name string, v T) error {
	if e := checkFinite(name, v); e != nil {
		return e
	}
	if v < 0 || v > 1 {
		return &InvalidInputError{Name: name, Reason: "must be in [0, 1]"}
	}
	return nil
}

func internalOf[T Float](index Complex[T], thickness, xi, wavelength T) (T, error) {
	q := qOf(index, xi)
	x := ((T(math.Pi) * (T(2) * T(2))) * (thickness / wavelength)) * q.Im
	return checkedValue(exp(-x))
}

func cascadeReflectanceOf[T Float](rf, tf, rfb, tfb, rb, a T) (T, error) {
	a2 := a * a
	den := T(1) - T(T(rfb*rb)*a2)
	if !(den > 0) {
		return 0, &NoValueError{Reason: "the reflection series does not converge"}
	}
	return checkedValue(rf + T(((tf*tfb)*(rb*a2))/den))
}

func cascadeTransmittanceOf[T Float](tf, rfb, rb, tb, a T) (T, error) {
	den := T(1) - T(T(rfb*rb)*(a*a))
	if !(den > 0) {
		return 0, &NoValueError{Reason: "the reflection series does not converge"}
	}
	return checkedValue(((tf * tb) * a) / den)
}

func bareInterface[T Float](p Polarization, ni, nt Complex[T], xi T) (T, T, error) {
	r, _ := coefficients(p, ni, nt, xi)
	_, t := coefficients(p, ni, nt, xi)
	trans, e := powerTransmittance(p, t, ni, nt, xi)
	return r.NormSqr(), trans, e
}

// InternalTransmittance returns exp(-4*pi*d*Im(q)/wavelength), a dimensionless
// one-pass flux fraction. Thickness and wavelength share a length unit; indices
// are dimensionless. InvalidInputError names layer, tangential_index, or
// wavelength in order; NoValueError means a nonfinite result.
func InternalTransmittance[T Float](layer Layer[T], tangentialIndex, wavelength T) (T, error) {
	if e := firstError(checkIncoherentLayer("layer", layer), checkNonNegative("tangential_index", tangentialIndex), checkPositive("wavelength", wavelength)); e != nil {
		return 0, e
	}
	return internalOf(layer.Index, layer.Thickness, tangentialIndex, wavelength)
}

// CascadeReflectance returns Rf+Tf*TfBack*Rb*a^2/(1-RfBack*Rb*a^2), dimensionless.
// All inputs are flux fractions in [0,1]. InvalidInputError names the first
// invalid argument in signature order, using snake_case names; NoValueError
// means the series does not converge or the result is nonfinite.
func CascadeReflectance[T Float](frontReflectance, frontTransmittance, frontReflectanceBack, frontTransmittanceBack, backReflectance, internal T) (T, error) {
	if e := firstError(checkUnit("front_reflectance", frontReflectance), checkUnit("front_transmittance", frontTransmittance), checkUnit("front_reflectance_back", frontReflectanceBack), checkUnit("front_transmittance_back", frontTransmittanceBack), checkUnit("back_reflectance", backReflectance), checkUnit("internal", internal)); e != nil {
		return 0, e
	}
	return cascadeReflectanceOf(frontReflectance, frontTransmittance, frontReflectanceBack, frontTransmittanceBack, backReflectance, internal)
}

// CascadeTransmittance returns Tf*Tb*a/(1-RfBack*Rb*a^2), dimensionless.
// All inputs are flux fractions in [0,1]. InvalidInputError names the first
// invalid argument in signature order, using snake_case names; NoValueError
// means the series does not converge or the result is nonfinite.
func CascadeTransmittance[T Float](frontTransmittance, frontReflectanceBack, backReflectance, backTransmittance, internal T) (T, error) {
	if e := firstError(checkUnit("front_transmittance", frontTransmittance), checkUnit("front_reflectance_back", frontReflectanceBack), checkUnit("back_reflectance", backReflectance), checkUnit("back_transmittance", backTransmittance), checkUnit("internal", internal)); e != nil {
		return 0, e
	}
	return cascadeTransmittanceOf(frontTransmittance, frontReflectanceBack, backReflectance, backTransmittance, internal)
}

func slabTerms[T Float](p Polarization, ambient T, slab Layer[T], exit, wavelength, angle T) ([7]T, error) {
	if e := firstError(checkPositive("ambient", ambient), checkIncoherentLayer("slab", slab), checkPositive("exit", exit), checkPositive("wavelength", wavelength), checkIncoherentAngle(angle)); e != nil {
		return [7]T{}, e
	}
	xi := ambient * sin(angle)
	n0, ne := ComplexReal(ambient), ComplexReal(exit)
	rf, tf, e := bareInterface(p, n0, slab.Index, xi)
	if e != nil {
		return [7]T{}, e
	}
	rfb, tfb, e := bareInterface(p, slab.Index, n0, xi)
	if e != nil {
		return [7]T{}, e
	}
	rb, tb, e := bareInterface(p, slab.Index, ne, xi)
	if e != nil {
		return [7]T{}, e
	}
	a, e := internalOf(slab.Index, slab.Thickness, xi, wavelength)
	return [7]T{rf, tf, rfb, tfb, rb, tb, a}, e
}

// SlabReflectance cascades the bare surfaces: Rf+Tf*TfBack*Rb*a^2/(1-RfBack*Rb*a^2).
// Output and indices are dimensionless, angle is radians, thickness and wavelength
// share a length unit. InvalidInputError names ambient, slab, exit, wavelength,
// or angle in order; NoValueError means no incident flux, divergence, or nonfinite output.
func SlabReflectance[T Float](polarization Polarization, ambient T, slab Layer[T], exit, wavelength, angle T) (T, error) {
	s, e := slabTerms(polarization, ambient, slab, exit, wavelength, angle)
	if e != nil {
		return 0, e
	}
	return cascadeReflectanceOf(s[0], s[1], s[2], s[3], s[4], s[6])
}

// SlabTransmittance cascades bare surfaces: Tf*Tb*a/(1-RfBack*Rb*a^2).
// Output and indices are dimensionless, angle is radians, thickness and wavelength
// share a length unit. InvalidInputError names ambient, slab, exit, wavelength,
// or angle in order; NoValueError means no incident flux, divergence, or nonfinite output.
func SlabTransmittance[T Float](polarization Polarization, ambient T, slab Layer[T], exit, wavelength, angle T) (T, error) {
	s, e := slabTerms(polarization, ambient, slab, exit, wavelength, angle)
	if e != nil {
		return 0, e
	}
	return cascadeTransmittanceOf(s[1], s[2], s[4], s[5], s[6])
}

func incoherentStackTerms[T Float](p Polarization, ambient T, layers []Layer[T], exit, wavelength, angle T) (T, T, error) {
	if e := checkPositive("ambient", ambient); e != nil {
		return 0, 0, e
	}
	for _, l := range layers {
		if e := checkIncoherentLayer("layers", l); e != nil {
			return 0, 0, e
		}
	}
	if e := firstError(checkPositive("exit", exit), checkPositive("wavelength", wavelength), checkIncoherentAngle(angle)); e != nil {
		return 0, 0, e
	}
	xi := ambient * sin(angle)
	n0 := ComplexReal(ambient)
	last := n0
	if len(layers) > 0 {
		last = layers[len(layers)-1].Index
	}
	rb, tb, e := bareInterface(p, last, ComplexReal(exit), xi)
	if e != nil {
		return 0, 0, e
	}
	for i := len(layers) - 1; i >= 0; i-- {
		l := layers[i]
		above := n0
		if i > 0 {
			above = layers[i-1].Index
		}
		rf, tf, err := bareInterface(p, above, l.Index, xi)
		if err != nil {
			return 0, 0, err
		}
		rfb, tfb, err := bareInterface(p, l.Index, above, xi)
		if err != nil {
			return 0, 0, err
		}
		a, err := internalOf(l.Index, l.Thickness, xi, wavelength)
		if err != nil {
			return 0, 0, err
		}
		r, err := cascadeReflectanceOf(rf, tf, rfb, tfb, rb, a)
		if err != nil {
			return 0, 0, err
		}
		tb, err = cascadeTransmittanceOf(tf, rfb, rb, tb, a)
		if err != nil {
			return 0, 0, err
		}
		rb = r
	}
	return rb, tb, nil
}

// IncoherentStackReflectance returns dimensionless R by cascading intensities
// from the exit toward the ambient. Indices are dimensionless, angle is radians,
// thicknesses and wavelength share a length unit. InvalidInputError names ambient,
// layers, exit, wavelength, or angle in order; NoValueError means no incident flux,
// a divergent cascade, or nonfinite output.
func IncoherentStackReflectance[T Float](polarization Polarization, ambient T, layers []Layer[T], exit, wavelength, angle T) (T, error) {
	r, _, e := incoherentStackTerms(polarization, ambient, layers, exit, wavelength, angle)
	return r, e
}

// IncoherentStackTransmittance returns dimensionless T by cascading intensities
// from the exit toward the ambient. Indices are dimensionless, angle is radians,
// thicknesses and wavelength share a length unit. InvalidInputError names ambient,
// layers, exit, wavelength, or angle in order; NoValueError means no incident flux,
// a divergent cascade, or nonfinite output.
func IncoherentStackTransmittance[T Float](polarization Polarization, ambient T, layers []Layer[T], exit, wavelength, angle T) (T, error) {
	_, t, e := incoherentStackTerms(polarization, ambient, layers, exit, wavelength, angle)
	return t, e
}

// IncoherentStackAbsorptance returns (1-R)-T, dimensionless, without clamping.
// Indices are dimensionless, angle is radians, thicknesses and wavelength share
// a length unit. InvalidInputError names ambient, layers, exit, wavelength, or
// angle in order; NoValueError means no incident flux, divergence, or nonfinite output.
func IncoherentStackAbsorptance[T Float](polarization Polarization, ambient T, layers []Layer[T], exit, wavelength, angle T) (T, error) {
	r, t, e := incoherentStackTerms(polarization, ambient, layers, exit, wavelength, angle)
	if e != nil {
		return 0, e
	}
	return checkedValue(1 - r - t)
}
