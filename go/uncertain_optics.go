package thinfilm

import "math"

// Quarter-wave design functions, ported from src/uncertain/optics.rs.

func dualOf(f func(x []dual) dual) func(v []float64) dual {
	return func(v []float64) dual {
		x := make([]dual, len(v))
		for i := range v {
			x[i] = dualVar(i, len(v), v[i])
		}
		return f(x)
	}
}

func opticsSpec[T Float](names []string, plain func(v []T) (T, error), f func(x []dual) dual) runSpec[T] {
	d := dualOf(f)
	return runSpec[T]{
		names: names, angle: -1, plainFirst: true, plain: plain,
		slope: func(v []float64, _ func([]float64) float64) []float64 { return d(v).g },
	}
}

func qwtSpec[T Float]() runSpec[T] {
	f := func(x []dual) dual {
		gap := x[0].sub(x[2]).mul(x[0].add(x[2]))
		return x[1].div(gap.sqrt().scale(4))
	}
	s := opticsSpec([]string{"index", "wavelength", "tangential_index"},
		func(v []T) (T, error) { return QuarterWaveThickness(v[0], v[1], v[2]) }, f)
	s.seam = "tangential_index"
	s.edge = func(v []float64) (float64, []float64) {
		x := dualSeeds(v)
		gap := x[0].sub(x[2]).mul(x[0].add(x[2]))
		return gap.v, gap.g
	}
	return s
}

func braggSpec[T Float](pairs uint32) runSpec[T] {
	return opticsSpec([]string{"high", "low", "ambient", "substrate"},
		func(v []T) (T, error) { return BraggReflectance(v[0], v[1], pairs, v[2], v[3]) },
		func(x []dual) dual {
			if pairs == 0 {
				q := x[2].sub(x[3]).div(x[2].add(x[3]))
				return q.mul(q)
			}
			g := x[0].div(x[1]).ln().scale(float64(pairs)).add(x[3].div(x[2]).ln().scale(0.5))
			t := g.tanh()
			return t.mul(t)
		})
}

func idealArSpec[T Float]() runSpec[T] {
	return opticsSpec([]string{"ambient", "substrate"},
		func(v []T) (T, error) { return IdealArIndex(v[0], v[1]) },
		func(x []dual) dual { return x[0].sqrt().mul(x[1].sqrt()) })
}

func qwArSpec[T Float]() runSpec[T] {
	return opticsSpec([]string{"ambient", "film", "substrate"},
		func(v []T) (T, error) { return QuarterWaveArReflectance(v[0], v[1], v[2]) },
		func(x []dual) dual {
			m := x[0].sqrt().mul(x[2].sqrt())
			h := m.mul(m).add(x[1].mul(x[1])).sqrt()
			r := m.sub(x[1]).div(h).mul(m.add(x[1]).div(h))
			return r.mul(r)
		})
}

func bandwidthDiff(x []dual) (diff, den dual) {
	return x[0].sub(x[1]), x[0].sqrt().mul(x[1].sqrt()).scale(2)
}

func bandwidthSpec[T Float]() runSpec[T] {
	side := func(x []dual, sign float64) dual {
		diff, den := bandwidthDiff(x)
		return diff.scale(sign).atan2(den).scale(4 / math.Pi)
	}
	s := runSpec[T]{
		names: []string{"high", "low"}, angle: -1, plainFirst: true, seam: "high",
		plain: func(v []T) (T, error) { return BraggBandwidth(v[0], v[1]) },
	}
	s.edge = func(v []float64) (float64, []float64) {
		diff, _ := bandwidthDiff(dualSeeds(v))
		return diff.v, diff.g
	}
	s.slope = func(v []float64, dev func([]float64) float64) []float64 {
		x := dualSeeds(v)
		diff, _ := bandwidthDiff(x)
		pos, neg := side(x, 1), side(x, -1)
		// A seam within two standard deviations of the difference: the larger side gives u.
		switch {
		case math.Abs(diff.v) <= 2*dev(diff.g):
			if dev(neg.g) > dev(pos.g) {
				return neg.g
			}
			return pos.g
		case diff.v > 0:
			return pos.g
		}
		return neg.g
	}
	return s
}

// QuarterWaveThicknessU propagates measured inputs through QuarterWaveThickness.
func QuarterWaveThicknessU[T Float](index, wavelength, tangentialIndex Measured[T]) (Result[T], error) {
	return uForm(qwtSpec[T](), index, wavelength, tangentialIndex)
}

// QuarterWaveThicknessPropagate takes values [index, wavelength, tangentialIndex].
func QuarterWaveThicknessPropagate[T Float](values, stdDev []T, correlation [][]T) (Result[T], error) {
	return propagateOne(qwtSpec[T](), values, stdDev, correlation, true)
}

// BraggReflectanceU propagates measured inputs through BraggReflectance; pairs is exact.
func BraggReflectanceU[T Float](high, low Measured[T], pairs uint32, ambient, substrate Measured[T]) (Result[T], error) {
	return uForm(braggSpec[T](pairs), high, low, ambient, substrate)
}

// BraggReflectancePropagate takes values [high, low, ambient, substrate].
func BraggReflectancePropagate[T Float](pairs uint32, values, stdDev []T, correlation [][]T) (Result[T], error) {
	return propagateOne(braggSpec[T](pairs), values, stdDev, correlation, true)
}

// IdealArIndexU propagates measured inputs through IdealArIndex.
func IdealArIndexU[T Float](ambient, substrate Measured[T]) (Result[T], error) {
	return uForm(idealArSpec[T](), ambient, substrate)
}

// IdealArIndexPropagate takes values [ambient, substrate].
func IdealArIndexPropagate[T Float](values, stdDev []T, correlation [][]T) (Result[T], error) {
	return propagateOne(idealArSpec[T](), values, stdDev, correlation, true)
}

// QuarterWaveArReflectanceU propagates measured inputs through QuarterWaveArReflectance.
func QuarterWaveArReflectanceU[T Float](ambient, film, substrate Measured[T]) (Result[T], error) {
	return uForm(qwArSpec[T](), ambient, film, substrate)
}

// QuarterWaveArReflectancePropagate takes values [ambient, film, substrate].
func QuarterWaveArReflectancePropagate[T Float](values, stdDev []T, correlation [][]T) (Result[T], error) {
	return propagateOne(qwArSpec[T](), values, stdDev, correlation, true)
}

// BraggBandwidthU propagates measured inputs through BraggBandwidth.
func BraggBandwidthU[T Float](high, low Measured[T]) (Result[T], error) {
	return uForm(bandwidthSpec[T](), high, low)
}

// BraggBandwidthPropagate takes values [high, low].
func BraggBandwidthPropagate[T Float](values, stdDev []T, correlation [][]T) (Result[T], error) {
	return propagateOne(bandwidthSpec[T](), values, stdDev, correlation, true)
}
