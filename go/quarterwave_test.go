package thinfilm

import "testing"

func TestQuarterWaveThicknessBraggReflectanceBraggBandwidthIdealArIndexQuarterWaveArReflectanceVCoatThicknessesReplay(t *testing.T) {
	quarterwaveReplay[float64](t)
	quarterwaveReplay[float32](t)
}

func quarterwaveReplay[T Float](t *testing.T) {
	thicknessErrors := 13
	if is32[T]() {
		thicknessErrors++
	}
	for _, c := range []struct {
		report     replayReport
		rows, errs int
	}{
		{replay3(t, "fixtures/values", "quarter_wave_thickness", QuarterWaveThickness[T]), 32, thicknessErrors},
		{replay[T](t, "fixtures/values", "bragg_reflectance", func(_ string, a []T) (T, error) { return BraggReflectance(a[0], a[1], count(a[2]), a[3], a[4]) }), 27, 16},
		{replay2(t, "fixtures/values", "bragg_bandwidth", BraggBandwidth[T]), 14, 8},
		{replay2(t, "data/ar_design", "ideal_ar_index", IdealArIndex[T]), 21, 8},
		{replay3(t, "data/ar_design", "quarter_wave_ar_reflectance", QuarterWaveArReflectance[T]), 31, 12},
		{replay[T](t, "data/ar_design", "v_coat_thicknesses", func(v string, a []T) (T, error) {
			r, e := VCoatThicknesses(a[0], a[1], a[2], a[3], a[4])
			if v == "outer" {
				return r[0], e
			}
			return r[1], e
		}), 70, 34},
	} {
		require(t, c.report.Rows == c.rows && c.report.ErrorRows == c.errs, "quarterwave counts")
	}
}
