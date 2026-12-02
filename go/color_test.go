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

func to32(a [3]float64) [3]float32 { return [3]float32{float32(a[0]), float32(a[1]), float32(a[2])} }

func TestCielchZeroAndNegativeHue(t *testing.T) {
	a := must(Cielch([3]float64{1, 0, -1}))
	b := must(Cielch([3]float64{1, 0, 0}))
	require(t, a[2] > 3 && b[2] == 0, "hue boundary")
}
