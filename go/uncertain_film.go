package thinfilm

// Real-valued film functions, ported from src/uncertain/film.rs.

func realQDual(ambient, n, angle dual) (q, gap dual) {
	xi := ambient.mul(angle.sin())
	gap = n.mul(n).sub(xi.mul(xi))
	return gap.sqrt(), gap
}

func filmGapSpec[T Float](names []string, angle int, plain func(v []T) (T, error), f func(x []dual) (dual, dual), gapOf func(x []dual) dual) runSpec[T] {
	s := runSpec[T]{names: names, angle: angle, plainFirst: true, plain: plain, seam: "film_index",
		slope: func(v []float64, _ func([]float64) float64) []float64 {
			d, _ := f(dualSeeds(v))
			return d.g
		}}
	s.edge = func(v []float64) (float64, []float64) {
		_, gap := f(dualSeeds(v))
		return gap.v, gap.g
	}
	return s
}

func extremumSpec[T Float](order T) runSpec[T] {
	return filmGapSpec([]string{"ambient", "film_index", "thickness", "angle"}, 3,
		func(v []T) (T, error) { return FilmExtremumWavelength(v[0], v[1], v[2], v[3], order) },
		func(x []dual) (dual, dual) {
			q, gap := realQDual(x[0], x[1], x[3])
			return dualConst(4, len(x)).mul(x[2]).mul(q).div(dualConst(float64(order), len(x))), gap
		}, nil)
}

func fringesSpec[T Float]() runSpec[T] {
	return filmGapSpec([]string{"ambient", "film_index", "angle", "wavelength_1", "wavelength_2"}, 2,
		func(v []T) (T, error) { return FilmThicknessFromFringes(v[0], v[1], v[2], v[3], v[4]) },
		func(x []dual) (dual, dual) {
			q, gap := realQDual(x[0], x[1], x[2])
			diff := x[3].sub(x[4])
			if diff.v < 0 {
				diff = diff.scale(-1)
			}
			n := len(x)
			return x[3].mul(x[4]).div(dualConst(2, n).mul(q).mul(diff)), gap
		}, nil)
}

// FilmExtremumWavelengthU propagates measured inputs through FilmExtremumWavelength; order is exact.
func FilmExtremumWavelengthU[T Float](ambient, filmIndex, thickness, angle Measured[T], order T) (Result[T], error) {
	return uForm(extremumSpec(order), ambient, filmIndex, thickness, angle)
}

// FilmExtremumWavelengthPropagate takes values [ambient, filmIndex, thickness, angle].
func FilmExtremumWavelengthPropagate[T Float](values, stdDev []T, order T, correlation [][]T) (Result[T], error) {
	return propagateOne(extremumSpec(order), values, stdDev, correlation, true)
}

// FilmThicknessFromFringesU propagates measured inputs through FilmThicknessFromFringes.
func FilmThicknessFromFringesU[T Float](ambient, filmIndex, angle, wavelength1, wavelength2 Measured[T]) (Result[T], error) {
	return uForm(fringesSpec[T](), ambient, filmIndex, angle, wavelength1, wavelength2)
}

// FilmThicknessFromFringesPropagate takes values [ambient, filmIndex, angle, wavelength1, wavelength2].
func FilmThicknessFromFringesPropagate[T Float](values, stdDev []T, correlation [][]T) (Result[T], error) {
	return propagateOne(fringesSpec[T](), values, stdDev, correlation, true)
}
