package thinfilm

import (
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
		{"ideal_ar_index", "data/ar_design", 21, 8},
		{"quarter_wave_ar_reflectance", "data/ar_design", 31, 12},
		{"v_coat_thicknesses", "data/ar_design", 70, 34},
	} {
		if is32[T]() && c.name == "quarter_wave_thickness" {
			c.errs++
		}
		r := replay[T](t, c.path, c.name, func(v string, a []T) (T, error) { return quarterwaveCall(c.name, v, a) })
		require(t, r.Rows == c.rows && r.ErrorRows == c.errs, "quarterwave counts")
	}
}
