package thinfilm

import "math"

// dual is a forward-mode number in float64, as the private dual type of
// src/uncertain/film.rs. Nominal values always come from the plain functions;
// the dual only gives slopes.
type dual struct {
	v float64
	g []float64
}

func dualConst(v float64, n int) dual { return dual{v: v, g: make([]float64, n)} }

func dualVar(i, n int, v float64) dual {
	d := dualConst(v, n)
	d.g[i] = 1
	return d
}

// dualSeeds returns one dual variable per input.
func dualSeeds[T Float](v []T) []dual {
	x := make([]dual, len(v))
	for i := range v {
		x[i] = dualVar(i, len(v), float64(v[i]))
	}
	return x
}

func (a dual) chain(v, slope float64) dual {
	g := make([]float64, len(a.g))
	for k, x := range a.g {
		g[k] = x * slope
	}
	return dual{v, g}
}

func (a dual) scale(s float64) dual { return a.chain(a.v*s, s) }
func (a dual) ln() dual             { return a.chain(math.Log(a.v), 1/a.v) }
func (a dual) tanh() dual {
	t := math.Tanh(a.v)
	return a.chain(t, 1-t*t)
}
func (a dual) sin() dual { return a.chain(math.Sin(a.v), math.Cos(a.v)) }
func (a dual) sqrt() dual {
	s := math.Sqrt(a.v)
	return a.chain(s, 0.5/s)
}

func (a dual) add(o dual) dual {
	g := make([]float64, len(a.g))
	for k := range g {
		g[k] = a.g[k] + o.g[k]
	}
	return dual{a.v + o.v, g}
}

func (a dual) sub(o dual) dual {
	g := make([]float64, len(a.g))
	for k := range g {
		g[k] = a.g[k] - o.g[k]
	}
	return dual{a.v - o.v, g}
}

func (a dual) mul(o dual) dual {
	g := make([]float64, len(a.g))
	for k := range g {
		g[k] = a.g[k]*o.v + a.v*o.g[k]
	}
	return dual{a.v * o.v, g}
}

func (a dual) div(o dual) dual {
	g := make([]float64, len(a.g))
	for k := range g {
		g[k] = (a.g[k] - a.v/o.v*o.g[k]) / o.v
	}
	return dual{a.v / o.v, g}
}

// atan2 returns atan2(a, x); a is the ordinate.
func (a dual) atan2(x dual) dual {
	den := a.v*a.v + x.v*x.v
	g := make([]float64, len(a.g))
	for k := range g {
		g[k] = (x.v*a.g[k] - a.v*x.g[k]) / den
	}
	return dual{math.Atan2(a.v, x.v), g}
}
