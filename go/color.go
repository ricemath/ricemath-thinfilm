package thinfilm

import "math"

func checkedTriple[T Float](r [3]T) ([3]T, error) {
	for _, v := range r {
		if _, e := checkedValue(v); e != nil {
			return [3]T{}, e
		}
	}
	return r, nil
}

func colorCheck[T Float](name string, a []T, f func(string, T) error) error {
	for _, v := range a {
		if e := f(name, v); e != nil {
			return e
		}
	}
	return nil
}

func sameLen[T Float](name string, a []T, n int) error {
	if len(a) != n {
		return &InvalidInputError{Name: name, Reason: "must have the same length as the spectrum"}
	}
	return colorCheck(name, a, checkFinite[T])
}

// Tristimulus returns [X,Y,Z]=100*sum(spectrum*weight)/sum(yWeights).
// Values are dimensionless with Y=100 for a perfect reflector. InvalidInputError
// names the first empty/nonfinite spectrum or mismatched/nonfinite weight slice;
// NoValueError means zero y-weight sum or a nonfinite result.
func Tristimulus[T Float](spectrum, xWeights, yWeights, zWeights []T) ([3]T, error) {
	if len(spectrum) == 0 {
		return [3]T{}, &InvalidInputError{Name: "spectrum", Reason: "must not be empty"}
	}
	if e := colorCheck("spectrum", spectrum, checkFinite[T]); e != nil {
		return [3]T{}, e
	}
	for i, a := range [][]T{xWeights, yWeights, zWeights} {
		if e := sameLen([]string{"x_weights", "y_weights", "z_weights"}[i], a, len(spectrum)); e != nil {
			return [3]T{}, e
		}
	}
	var sx, sy, sz, w T
	for i, s := range spectrum {
		sx = T(s*xWeights[i]) + sx
		sy = T(s*yWeights[i]) + sy
		sz = T(s*zWeights[i]) + sz
		w += yWeights[i]
	}
	if abs(w) <= 0 {
		return [3]T{}, &NoValueError{Reason: "the sum of the y weights is 0"}
	}
	k := T(100) / w
	return checkedTriple([3]T{sx * k, sy * k, sz * k})
}

// Chromaticity returns dimensionless [X/(X+Y+Z),Y/(X+Y+Z)]. InvalidInputError
// names nonfinite xyz; NoValueError means zero sum or nonfinite output.
func Chromaticity[T Float](xyz [3]T) ([2]T, error) {
	if e := colorCheck("xyz", xyz[:], checkFinite[T]); e != nil {
		return [2]T{}, e
	}
	sum := (xyz[0] + xyz[1]) + xyz[2]
	if abs(sum) <= 0 {
		return [2]T{}, &NoValueError{Reason: "X + Y + Z is 0"}
	}
	return checkedPair([2]T{xyz[0] / sum, xyz[1] / sum})
}

// Cielab returns dimensionless [116*f(Y/Yn)-16,500*(f(X/Xn)-f(Y/Yn)),
// 200*(f(Y/Yn)-f(Z/Zn))], f(t)=cbrt(t) above (6/29)^3, otherwise
// t*841/108+4/29. InvalidInputError names negative/nonfinite xyz or nonpositive/
// nonfinite white; NoValueError means nonfinite output. Both inputs share a scale.
func Cielab[T Float](xyz, white [3]T) ([3]T, error) {
	if e := colorCheck("xyz", xyz[:], checkNonNegative[T]); e != nil {
		return [3]T{}, e
	}
	if e := colorCheck("white", white[:], checkPositive[T]); e != nil {
		return [3]T{}, e
	}
	tx, ty, tz := xyz[0]/white[0], xyz[1]/white[1], xyz[2]/white[2]
	d3, c1, c2 := T(216.0/24389), T(841.0/108), T(4.0/29)
	f := func(t T) T {
		if t > d3 {
			return cbrt(t)
		}
		return T(t*c1) + c2
	}
	diff := func(a, b T) T {
		if a <= d3 && b <= d3 {
			return (a - b) * c1
		}
		return f(a) - f(b)
	}
	l := ty * T(24389.0/27)
	if ty > d3 {
		l = T(T(116)*cbrt(ty)) - T(16)
	}
	return checkedTriple([3]T{l, T(500) * diff(tx, ty), T(200) * diff(ty, tz)})
}

// XyzFromCielab inverts Cielab: fy=(L+16)/116, fx=fy+a/500, fz=fy-b/200;
// XYZ=white*finv(f), finv(f)=f³ above 6/29, else 3*(6/29)²*(f-4/29).
// XYZ uses the white scale. InvalidInputError names nonfinite lab or nonpositive/
// nonfinite white; NoValueError means nonfinite output.
func XyzFromCielab[T Float](lab, white [3]T) ([3]T, error) {
	if e := colorCheck("lab", lab[:], checkFinite[T]); e != nil {
		return [3]T{}, e
	}
	if e := colorCheck("white", white[:], checkPositive[T]); e != nil {
		return [3]T{}, e
	}
	fy := (lab[0] + T(16)) / T(116)
	fx, fz := fy+lab[1]/T(500), fy-lab[2]/T(200)
	edge, c1, c2 := T(6.0/29), T(3.0*(6.0/29)*(6.0/29)), T(4.0/29)
	inv := func(f T) T {
		if f > edge {
			return f * f * f
		}
		return c1 * (f - c2)
	}
	return checkedTriple([3]T{white[0] * inv(fx), white[1] * inv(fy), white[2] * inv(fz)})
}

func hue[T Float](b, a T) T {
	h := atan2(b, a)
	if h < 0 {
		return h + T(2)*T(math.Pi)
	}
	return h
}

// Cielch returns [L,hypot(a,b),atan2(b,a)] with hue in [0,2*pi) radians;
// L and chroma are dimensionless. InvalidInputError names nonfinite lab;
// NoValueError means nonfinite output.
func Cielch[T Float](lab [3]T) ([3]T, error) {
	if e := colorCheck("lab", lab[:], checkFinite[T]); e != nil {
		return [3]T{}, e
	}
	return checkedTriple([3]T{lab[0], hypot(lab[1], lab[2]), hue(lab[2], lab[1])})
}

// DeltaE76 returns dimensionless hypot(hypot(dL,da),db). InvalidInputError
// names the first nonfinite lab1 or lab2; NoValueError means nonfinite output.
func DeltaE76[T Float](lab1, lab2 [3]T) (T, error) {
	if e := colorCheck("lab1", lab1[:], checkFinite[T]); e != nil {
		return 0, e
	}
	if e := colorCheck("lab2", lab2[:], checkFinite[T]); e != nil {
		return 0, e
	}
	return checkedValue(hypot(hypot(lab2[0]-lab1[0], lab2[1]-lab1[1]), lab2[2]-lab1[2]))
}
func pow7[T Float](x T) T { x2 := x * x; return x2 * x2 * x2 * x }

// DeltaE2000 returns dimensionless CIEDE2000 with kL=kC=kH=1:
// sqrt((dL/Sl)²+(dC/Sc)²+(dH/Sh)²+Rt*(dC/Sc)*(dH/Sh)).
// InvalidInputError names the first nonfinite lab1 or lab2;
// NoValueError means nonfinite output.
func DeltaE2000[T Float](lab1, lab2 [3]T) (T, error) {
	if e := colorCheck("lab1", lab1[:], checkFinite[T]); e != nil {
		return 0, e
	}
	if e := colorCheck("lab2", lab2[:], checkFinite[T]); e != nil {
		return 0, e
	}
	twoPi, p25 := T(2)*T(math.Pi), T(6103515625)
	l1, a1, b1 := lab1[0], lab1[1], lab1[2]
	l2, a2, b2 := lab2[0], lab2[1], lab2[2]
	cm := (hypot(a1, b1) + hypot(a2, b2)) * T(.5)
	cm7 := pow7(cm)
	g := (1 - sqrt(cm7/(cm7+p25))) * T(.5)
	ap1, ap2 := a1*(1+g), a2*(1+g)
	c1, c2 := hypot(ap1, b1), hypot(ap2, b2)
	h1, h2 := hue(b1, ap1), hue(b2, ap2)
	prod := c1 * c2
	zero := abs(prod) <= 0
	dh := h2 - h1
	if dh > T(math.Pi) {
		dh -= twoPi
	} else if dh < -T(math.Pi) {
		dh += twoPi
	}
	if zero {
		dh = 0
	}
	bigDh := T(2) * sqrt(prod) * sin(dh*T(.5))
	dl, dc := l2-l1, c2-c1
	lm, cmp := (l1+l2)*T(.5), (c1+c2)*T(.5)
	hs := h1 + h2
	hm := hs
	if !zero {
		switch {
		case abs(h1-h2) <= T(math.Pi):
			hm = hs * T(.5)
		case hs < twoPi:
			hm = (hs + twoPi) * T(.5)
		default:
			hm = (hs - twoPi) * T(.5)
		}
	}
	return deltaEWeighted(dl, dc, bigDh, lm, cmp, hm)
}

func deltaEWeighted[T Float](dl, dc, bigDh, lm, cmp, hm T) (T, error) {
	deg, p25 := T(math.Pi/180), T(6103515625)
	t := T(1) - T(T(.17)*cos(hm-T(30)*deg))
	t += T(T(.24) * cos(T(2)*hm))
	t += T(T(.32) * cos(T(T(3)*hm)+T(T(6)*deg)))
	t -= T(T(.20) * cos(T(T(4)*hm)-T(T(63)*deg)))
	z := (hm/deg - T(275)) / T(25)
	dtheta := T(30) * deg * exp(-T(z*z))
	cp7 := pow7(cmp)
	rc := T(2) * sqrt(cp7/(cp7+p25))
	l50 := (lm - T(50)) * (lm - T(50))
	sl := T(1) + T(T(.015)*l50/sqrt(T(20)+l50))
	sc := T(1) + T(T(.045)*cmp)
	sh := T(1) + T(T(.015)*cmp*t)
	rt := -sin(T(2)*dtheta) * rc
	x, y, w := dl/sl, dc/sc, bigDh/sh
	radicand := T(T(T(x*x)+T(y*y))+T(w*w)) + T(rt*y*w)
	v, e := checkedValue(radicand)
	if e != nil {
		return 0, e
	}
	return checkedValue(sqrt(fmax(v, T(0))))
}
