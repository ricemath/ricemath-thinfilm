package thinfilm

import (
	"math"
	"testing"
)

func quarterwaveCall[T Float](name, v string, a []T) (T, error) {
	switch name {
	case "quarter_wave_thickness":
		return QuarterWaveThickness(a[0], a[1], a[2])
	case "bragg_reflectance":
		return BraggReflectance(a[0], a[1], count(a[2]), a[3], a[4])
	case "bragg_bandwidth":
		return BraggBandwidth(a[0], a[1])
	case "ideal_ar_index":
		return IdealArIndex(a[0], a[1])
	case "quarter_wave_ar_reflectance":
		return QuarterWaveArReflectance(a[0], a[1], a[2])
	default:
		r, e := VCoatThicknesses(a[0], a[1], a[2], a[3], a[4])
		if v == "outer" {
			return r[0], e
		}
		return r[1], e
	}
}

func TestQuarterWaveThicknessBraggReflectanceBraggBandwidthIdealArIndexQuarterWaveArReflectanceVCoatThicknessesReplay(t *testing.T) {
	quarterwaveReplay[float64](t)
	quarterwaveReplay[float32](t)
}

func quarterwaveReplay[T Float](t *testing.T) {
	for _, c := range []struct {
		name, path string
		rows, errs int
	}{
		{"quarter_wave_thickness", "fixtures/values", 32, 13},
		{"bragg_reflectance", "fixtures/values", 27, 16},
		{"bragg_bandwidth", "fixtures/values", 14, 8},
		{"ideal_ar_index", "data/ar_design", 21, -1},
		{"quarter_wave_ar_reflectance", "data/ar_design", 31, -1},
		{"v_coat_thicknesses", "data/ar_design", 70, -1},
	} {
		if is32[T]() && c.name == "quarter_wave_thickness" {
			c.errs++
		}
		r := replay[T](t, c.path, c.name, func(v string, a []T) (T, error) { return quarterwaveCall(c.name, v, a) })
		require(t, r.Rows == c.rows && (c.errs < 0 || r.ErrorRows == c.errs), "quarterwave counts")
	}
}

func TestQuarterWaveThicknessBraggReflectanceBraggBandwidthProperties(t *testing.T) {
	quarterwaveProperties[float64](t)
	quarterwaveProperties[float32](t)
	_, e := QuarterWaveThickness(1.0, 550, 1.2)
	expectError(t, e, "NoValue")
	_, e = BraggReflectance(-1.0, 1.46, 5, 1, 1.52)
	expectError(t, e, "high")
	for _, c := range [][2]float64{
		{must(QuarterWaveThickness(float64(1.5), 550, .5)), float64(must(QuarterWaveThickness(float32(1.5), 550, .5)))},
		{must(BraggReflectance(float64(2.5), 1.5, 5, 1, 1.25)), float64(must(BraggReflectance(float32(2.5), 1.5, 5, 1, 1.25)))},
		{must(BraggBandwidth(float64(2.5), 1.5)), float64(must(BraggBandwidth(float32(2.5), 1.5)))},
	} {
		require(t, math.Abs(c[1]/c[0]-1) < 1e-5, "f32 agreement")
	}
}

func quarterwaveProperties[T Float](t *testing.T) {
	for _, n := range []T{1, 1.38, 1.5, 2.4, 2.5, 4} {
		require(t, closeTo(must(QuarterWaveThickness(n, 550, 0)), T(550)/(4*n), 4), "normal thickness")
	}
	previous := T(0)
	for pairs := uint32(0); pairs <= 40; pairs++ {
		r := must(BraggReflectance(T(2.4), T(1.46), pairs, T(1), T(1.52)))
		require(t, r <= 1 && r >= previous, "mirror monotonicity")
		previous = r
	}
	bare := must(BraggReflectance(T(2.4), T(1.46), 0, T(1), T(1.52)))
	ratio := (T(1) - T(1.52)) / (T(1) + T(1.52))
	require(t, closeTo(bare, ratio*ratio, 16) && previous > bare, "zero pairs substrate")
	many := must(BraggReflectance(T(2.5), T(1.5), 2000, T(1), T(1.25)))
	require(t, isFinite(many) && many <= 1, "many pairs")
	for _, c := range [][2]T{{2.4, 1.46}, {3.5, 1.45}, {1000, .001}, {2, 2}, {2.5, 1.5}} {
		a := must(BraggBandwidth(c[0], c[1]))
		b := must(BraggBandwidth(c[1], c[0]))
		require(t, closeTo(a, b, 0), "bandwidth symmetry")
	}
	require(t, closeTo(must(BraggBandwidth(T(2), T(2))), T(0), 0), "equal bandwidth")
}
