package thinfilm

// Incoherent cascade functions, ported from src/uncertain/film.rs.

func cascadeR(x []dual) dual {
	a2 := x[5].mul(x[5])
	den := dualConst(1, len(x[0].g)).sub(x[2].mul(x[4]).mul(a2))
	return x[0].add(x[1].mul(x[3]).mul(x[4].mul(a2)).div(den))
}

func cascadeT(ft, frb, br, bt, in dual) dual {
	den := dualConst(1, len(ft.g)).sub(frb.mul(br).mul(in.mul(in)))
	return ft.mul(bt).mul(in).div(den)
}

func cascadeRSpec[T Float]() runSpec[T] {
	s := opticsSpec([]string{
		"front_reflectance", "front_transmittance", "front_reflectance_back",
		"front_transmittance_back", "back_reflectance", "internal",
	},
		func(v []T) (T, error) { return CascadeReflectance(v[0], v[1], v[2], v[3], v[4], v[5]) }, cascadeR)
	s.unit = true
	return s
}

func cascadeTSpec[T Float]() runSpec[T] {
	s := opticsSpec([]string{
		"front_transmittance", "front_reflectance_back", "back_reflectance",
		"back_transmittance", "internal",
	},
		func(v []T) (T, error) { return CascadeTransmittance(v[0], v[1], v[2], v[3], v[4]) },
		func(x []dual) dual { return cascadeT(x[0], x[1], x[2], x[3], x[4]) })
	s.unit = true
	return s
}

// CascadeReflectanceU propagates measured inputs through CascadeReflectance.
func CascadeReflectanceU[T Float](frontReflectance, frontTransmittance, frontReflectanceBack, frontTransmittanceBack, backReflectance, internal Measured[T]) (Result[T], error) {
	return uForm(cascadeRSpec[T](), frontReflectance, frontTransmittance, frontReflectanceBack, frontTransmittanceBack, backReflectance, internal)
}

// CascadeReflectancePropagate takes the six plain inputs in plain order.
func CascadeReflectancePropagate[T Float](values, stdDev []T, correlation [][]T) (Result[T], error) {
	return propagateOne(cascadeRSpec[T](), values, stdDev, correlation, true)
}

// CascadeTransmittanceU propagates measured inputs through CascadeTransmittance.
func CascadeTransmittanceU[T Float](frontTransmittance, frontReflectanceBack, backReflectance, backTransmittance, internal Measured[T]) (Result[T], error) {
	return uForm(cascadeTSpec[T](), frontTransmittance, frontReflectanceBack, backReflectance, backTransmittance, internal)
}

// CascadeTransmittancePropagate takes the five plain inputs in plain order.
func CascadeTransmittancePropagate[T Float](values, stdDev []T, correlation [][]T) (Result[T], error) {
	return propagateOne(cascadeTSpec[T](), values, stdDev, correlation, true)
}
