package thinfilm

import (
	"math"
	"testing"
)

func TestColorReplay(t *testing.T) { colorReplay[float64](t); colorReplay[float32](t) }
func colorReplay[T Float](t *testing.T) {
	total := 0
	for _, c := range []struct {
		name       string
		rows, errs int
		f          func(string, []T) (T, error)
	}{
		{"tristimulus", 27, 6, func(v string, a []T) (T, error) {
			q := quarters(a)
			r, e := Tristimulus(q[0], q[1], q[2], q[3])
			return element(v, r[:]), e
		}},
		{"chromaticity", 17, 5, func(v string, a []T) (T, error) { r, e := Chromaticity(triple(a)); return element(v, r[:]), e }},
		{"cielab", 35, 8, func(v string, a []T) (T, error) { r, e := Cielab(triple(a), triple(a[3:])); return element(v, r[:]), e }},
	} {
		r := replay[T](t, "fixtures/values", c.name, c.f)
		require(t, r.Rows == c.rows && r.ErrorRows == c.errs, "color counts")
		total += r.Rows
	}
	require(t, total == 79, "main color total")
	total = 0
	for _, name := range []string{"xyz_from_cielab", "cielch", "delta_e76", "delta_e2000"} {
		r := replay[T](t, "data/color2", name, func(v string, a []T) (T, error) {
			switch name {
			case "xyz_from_cielab":
				r, e := XyzFromCielab(triple(a), triple(a[3:]))
				return element(v, r[:]), e
			case "cielch":
				r, e := Cielch(triple(a))
				return element(v, r[:]), e
			case "delta_e76":
				return DeltaE76(triple(a), triple(a[3:]))
			default:
				return DeltaE2000(triple(a), triple(a[3:]))
			}
		})
		require(t, r.Rows > 30 && r.ErrorRows >= 4 && r.XRows > 20, "color2 coverage")
		total += r.Rows
	}
	require(t, total == 358, "color2 total")
}

func TestCielabChromaticityProperties(t *testing.T) {
	colorProperties[float64](t)
	colorProperties[float32](t)
}

func colorProperties[T Float](t *testing.T) {
	for _, y := range [][]T{{1}, {.2, 1.5, 3, .01}, {1e-20, 4, 1e20}, {1, -.25, .5}} {
		s, x, z := make([]T, len(y)), make([]T, len(y)), make([]T, len(y))
		for i, v := range y {
			s[i] = 1
			x[i] = v + 1
			z[i] = v * 2
		}
		r := must(Tristimulus(s, x, y, z))
		require(t, closeTo(r[1], T(100), 4), "perfect reflector")
	}
	for _, w := range [][3]T{{1, 1, 1}, {95.047, 100, 108.883}, {96.42, 100, 82.51}} {
		r := must(Cielab(w, w))
		require(t, abs(r[0]-100) <= T(1e-12) && abs(r[1]) <= T(1e-12) && abs(r[2]) <= T(1e-12), "white point")
	}
	w := [3]T{95.047, 100, 108.883}
	black := must(Cielab([3]T{}, w))
	require(t, black == [3]T{}, "black")
	dark := must(Cielab([3]T{1e-30, 1e-30, 1e-30}, w))
	require(t, dark[0] > 1e-30 && dark[0] < 1e-28, "dark linear segment")
	for _, xyz := range [][3]T{{0, 1, 0}, {5, 0, 0}, {0, 0, 5}, {1e-30, 2e-30, 3e-30}, {1e30, 1e30, 1e30}, {2, 3, 0}, {1e-8, 1e-8, 1e8}, {1e8, 1e-8, 1e-8}, {100, 0, 1e-6}, {.2, .3, .5}} {
		for _, v := range [][3]T{xyz, {xyz[0] + 1, xyz[1] + 2, xyz[2] + .5}} {
			xy := must(Chromaticity(v))
			require(t, xy[0] >= 0 && xy[1] >= 0 && float64(xy[0])+float64(xy[1])-1 <= 4*eps[T](), "chromaticity bounds")
		}
	}
}

func TestTristimulusScalingAndInvalidSlices(t *testing.T) {
	for _, q := range [][4][]float64{{{.5}, {1.5}, {2.5}, {.5}}, {{.5, .25, 1, .125}, {1, 2, .5, 4}, {.5, 1, 2, 1}, {.25, .5, 1, 2}}, {{1e30, 1e-30}, {1, 2}, {3, 4}, {5, 6}}} {
		before := must(Tristimulus(q[0], q[1], q[2], q[3]))
		for j := 1; j < 4; j++ {
			for i := range q[j] {
				q[j][i] *= 7
			}
		}
		after := must(Tristimulus(q[0], q[1], q[2], q[3]))
		for i := range before {
			require(t, math.Abs(before[i]-after[i]) <= 1e-14*math.Max(math.Abs(before[i]), math.Abs(after[i])), "weight scaling")
		}
	}
	one, two := []float64{1}, []float64{1, .2}
	for _, c := range []struct {
		s, x, y, z []float64
		name       string
	}{{nil, one, one, one, "spectrum"}, {two, one, two, two, "x_weights"}, {two, two, one, two, "y_weights"}, {one, one, one, two, "z_weights"}, {two, one, []float64{math.NaN()}, nil, "x_weights"}, {one, one, []float64{0}, one, "NoValue"}} {
		_, e := Tristimulus(c.s, c.x, c.y, c.z)
		expectError(t, e, c.name)
	}
	_, e := Tristimulus[float32](nil, nil, nil, nil)
	expectError(t, e, "spectrum")
	_, e = Chromaticity([3]float64{})
	expectError(t, e, "NoValue")
	_, e = Cielab([3]float64{-1, 1, 1}, [3]float64{1, 1, 1})
	expectError(t, e, "xyz")
	_, e = Cielab([3]float64{1, 1, 1}, [3]float64{1, 0, 1})
	expectError(t, e, "white")
}

var colorLabs = [][3]float64{{50, 20, -30}, {5, 1, 2}, {95, -60, 70}, {60, 0, 0}, {30, 80, 1}}

func TestCielabInverseCielchDeltaE76DeltaE2000(t *testing.T) {
	w := [3]float64{95.047, 100, 108.883}
	for i, a := range colorLabs {
		xyz := must(XyzFromCielab(a, w))
		back := must(Cielab(xyz, w))
		back32 := must(Cielab(must(XyzFromCielab(to32(a), to32(w))), to32(w)))
		for j := range a {
			require(t, math.Abs(back[j]-a[j]) <= 1e-9 && math.Abs(float64(back32[j])-a[j]) <= 1e-3, "inverse round trip")
		}
		lch := must(Cielch(a))
		require(t, lch[0] == a[0] && lch[1] >= 0 && lch[2] >= 0 && lch[2] < 2*math.Pi, "LCh range")
		require(t, math.Abs(lch[1]-math.Hypot(a[1], a[2])) < 1e-12, "chroma")
		origin := must(DeltaE76(a, [3]float64{}))
		require(t, math.Abs(origin-math.Hypot(math.Hypot(a[0], a[1]), a[2])) < 1e-12, "vector length")
		for _, b := range colorLabs[i:] {
			for j, f := range []func([3]float64, [3]float64) (float64, error){DeltaE76[float64], DeltaE2000[float64]} {
				d := must(f(a, b))
				r := must(f(b, a))
				require(t, math.Abs(d-r) < 1e-12, "symmetry")
				zero := must(f(a, a))
				require(t, zero == 0, "equal colors")
				fs := []func([3]float32, [3]float32) (float32, error){DeltaE76[float32], DeltaE2000[float32]}
				d32 := must(fs[j](to32(a), to32(b)))
				require(t, math.Abs(float64(d32)-d) <= 1e-4*math.Max(d, 1), "difference f32")
			}
		}
	}
}

func TestColorF32Agrees(t *testing.T) {
	s, x, y, z := []float64{.25, .5, .75, 1}, []float64{.1, .4, .2, .8}, []float64{.3, .9, .2, .5}, []float64{.6, .1, .4, .2}
	f := func(a []float64) []float32 {
		r := make([]float32, len(a))
		for i, v := range a {
			r[i] = float32(v)
		}
		return r
	}
	a := must(Tristimulus(s, x, y, z))
	b := must(Tristimulus(f(s), f(x), f(y), f(z)))
	for i := range a {
		require(t, math.Abs(float64(b[i])-a[i]) <= 1e-5*math.Max(math.Abs(a[i]), math.Abs(float64(b[i]))), "tristimulus f32")
	}
	for _, v := range [][3]float64{{41.24, 21.26, 1.93}, {0, 1, 0}, {1e-20, 2e-20, 3e-20}} {
		a := must(Chromaticity(v))
		b := must(Chromaticity(to32(v)))
		for i := range a {
			require(t, math.Abs(float64(b[i])-a[i]) <= 1e-5*math.Max(math.Abs(a[i]), math.Abs(float64(b[i]))), "chromaticity f32")
		}
	}
	w := [3]float64{95.047, 100, 108.883}
	for _, v := range [][3]float64{{20, 30, 40}, {.5, .3, .1}, w} {
		a := must(Cielab(v, w))
		b := must(Cielab(to32(v), to32(w)))
		for i := range a {
			require(t, math.Abs(float64(b[i])-a[i]) <= 1e-5*math.Max(math.Abs(a[i]), math.Abs(float64(b[i]))), "CIELAB f32")
		}
	}
}

func to32(a [3]float64) [3]float32 { return [3]float32{float32(a[0]), float32(a[1]), float32(a[2])} }

func TestCielchZeroAndNegativeHue(t *testing.T) {
	a := must(Cielch([3]float64{1, 0, -1}))
	b := must(Cielch([3]float64{1, 0, 0}))
	require(t, a[2] > 3 && b[2] == 0, "hue boundary")
}
