package thinfilm

import "math"

func checkedValue[T Float](v T) (T, error) {
	if !isFinite(v) {
		return 0, &NoValueError{Reason: "the result is not finite"}
	}
	return v, nil
}

func checkAngle[T Float](a T) error {
	if e := checkFinite("angle", a); e != nil {
		return e
	}
	if a < 0 || a >= T(math.Pi)*T(.5) {
		return &InvalidInputError{Name: "angle", Reason: "must be at least 0 and less than pi/2"}
	}
	return nil
}

func angleInputs[T Float](incident, transmitted T) error {
	if e := checkPositive("incident", incident); e != nil {
		return e
	}
	return checkPositive("transmitted", transmitted)
}

// BrewsterAngle returns atan(transmitted/incident), in radians. InvalidInputError
// names the first nonpositive or nonfinite index; NoValueError means nonfinite output.
func BrewsterAngle[T Float](incident, transmitted T) (T, error) {
	if e := angleInputs(incident, transmitted); e != nil {
		return 0, e
	}
	return checkedValue(atan2(transmitted, incident))
}

// CriticalAngle returns asin(transmitted/incident), in radians. InvalidInputError
// names an invalid index; NoValueError means no total reflection or nonfinite output.
func CriticalAngle[T Float](incident, transmitted T) (T, error) {
	if e := angleInputs(incident, transmitted); e != nil {
		return 0, e
	}
	if transmitted >= incident {
		return 0, &NoValueError{Reason: "no total internal reflection"}
	}
	gap := sqrt((incident - transmitted) * (incident + transmitted))
	return checkedValue(atan2(transmitted, gap))
}

// RefractionAngle returns asin(incident*sin(angle)/transmitted), in radians.
// InvalidInputError names an invalid index or angle outside [0,pi/2);
// NoValueError means total reflection or a nonfinite result.
func RefractionAngle[T Float](incident, transmitted, angle T) (T, error) {
	if e := angleInputs(incident, transmitted); e != nil {
		return 0, e
	}
	if e := checkAngle(angle); e != nil {
		return 0, e
	}
	s := T(incident*sin(angle)) / transmitted
	if s > 1 {
		return 0, &NoValueError{Reason: "total internal reflection"}
	}
	return checkedValue(atan2(s, sqrt((1-s)*(1+s))))
}

// TirPhaseShifts returns [s,p] phases -2*atan2(w,cos(angle)) and
// -2*atan2(w,n*n*cos(angle)), with n=transmitted/incident and w=sqrt(sin²(angle)-n²).
// Units are radians. InvalidInputError names invalid indices or angle;
// NoValueError means no total reflection or a nonfinite result.
func TirPhaseShifts[T Float](incident, transmitted, angle T) ([2]T, error) {
	if e := angleInputs(incident, transmitted); e != nil {
		return [2]T{}, e
	}
	if e := checkAngle(angle); e != nil {
		return [2]T{}, e
	}
	if transmitted >= incident {
		return [2]T{}, &NoValueError{Reason: "no total internal reflection"}
	}
	n, s, c := transmitted/incident, sin(angle), cos(angle)
	w2 := T(s*s) - T(n*n)
	if w2 <= 0 {
		return [2]T{}, &NoValueError{Reason: "angle is not beyond the critical angle"}
	}
	w := sqrt(w2)
	return checkedPair([2]T{-T(atan2(w, c) * 2), -T(atan2(w, n*n*c) * 2)})
}

// TirPhaseDifference returns p-s in radians, with the errors of TirPhaseShifts.
func TirPhaseDifference[T Float](incident, transmitted, angle T) (T, error) {
	r, e := TirPhaseShifts(incident, transmitted, angle)
	if e != nil {
		return 0, e
	}
	return checkedValue(r[1] - r[0])
}

// PenetrationDepth returns wavelength/(2*pi*incident*sqrt(sin²(angle)-n²)),
// the field 1/e depth in the wavelength unit. InvalidInputError names invalid
// indices, angle, or wavelength; NoValueError means no TIR or nonfinite output.
func PenetrationDepth[T Float](incident, transmitted, angle, wavelength T) (T, error) {
	if e := angleInputs(incident, transmitted); e != nil {
		return 0, e
	}
	if e := checkAngle(angle); e != nil {
		return 0, e
	}
	if e := checkPositive("wavelength", wavelength); e != nil {
		return 0, e
	}
	if transmitted >= incident {
		return 0, &NoValueError{Reason: "no total internal reflection"}
	}
	s := sin(angle)
	gap := T(s*s) - T((transmitted/incident)*(transmitted/incident))
	if gap <= 0 {
		return 0, &NoValueError{Reason: "angle is not beyond the critical angle"}
	}
	denominator := T(2) * T(math.Pi) * incident * sqrt(gap)
	return checkedValue(wavelength / denominator)
}

func checkedPair[T Float](r [2]T) ([2]T, error) {
	for _, v := range r {
		if _, e := checkedValue(v); e != nil {
			return [2]T{}, e
		}
	}
	return r, nil
}
