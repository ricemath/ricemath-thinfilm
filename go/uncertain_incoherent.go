package thinfilm

import "math"

// Internal transmittance, ported from src/uncertain/film.rs (internal_dual).

func (a dual) exp() dual {
	e := math.Exp(a.v)
	return a.chain(e, e)
}

// qDual returns q = sqrt(n^2 - xi^2) as (re, im): the value has the branch of
// the plain function, the slope is dz / (2 q).
func qDual(nre, nim, xi dual) (re, im dual) {
	q := qOf(Complex[float64]{Re: nre.v, Im: nim.v}, xi.v)
	zre := nre.mul(nre).sub(nim.mul(nim)).sub(xi.mul(xi))
	zim := nre.mul(nim).scale(2)
	re, im = dualConst(q.Re, len(xi.g)), dualConst(q.Im, len(xi.g))
	for k := range xi.g {
		s := Complex[float64]{Re: zre.g[k], Im: zim.g[k]}.div(Complex[float64]{Re: 2 * q.Re, Im: 2 * q.Im})
		re.g[k], im.g[k] = s.Re, s.Im
	}
	return re, im
}

func internalSpec[T Float]() runSpec[T] {
	return runSpec[T]{
		names: []string{"layer.index.re", "layer.index.im", "layer.thickness", "tangential_index", "wavelength"},
		angle: -1, plainFirst: true,
		plain: func(v []T) (T, error) {
			return InternalTransmittance(Layer[T]{Index: Complex[T]{Re: v[0], Im: v[1]}, Thickness: v[2]}, v[3], v[4])
		},
		slope: func(v []float64, _ func([]float64) float64) []float64 {
			x := dualSeeds(v)
			_, qim := qDual(x[0], x[1], x[3])
			e := dualConst(4*math.Pi, len(x)).mul(x[2].div(x[4])).mul(qim)
			return e.scale(-1).exp().g
		},
	}
}

// InternalTransmittanceU propagates measured inputs through InternalTransmittance.
func InternalTransmittanceU[T Float](indexRe, indexIm, thickness, tangentialIndex, wavelength Measured[T]) (Result[T], error) {
	v, u := measuredSplit(indexRe, indexIm, thickness, tangentialIndex, wavelength)
	return propagateOne(internalSpec[T](), v, u, nil, true)
}

// InternalTransmittancePropagate takes values [index.re, index.im, thickness, tangentialIndex, wavelength].
func InternalTransmittancePropagate[T Float](values, stdDev []T, correlation [][]T) (Result[T], error) {
	return propagateOne(internalSpec[T](), values, stdDev, correlation, true)
}
