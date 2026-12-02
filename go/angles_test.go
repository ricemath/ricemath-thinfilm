package thinfilm

import (
	"errors"
	"math"
	"testing"
)

func TestAnglesReplay(t *testing.T) { angleReplay[float64](t); angleReplay[float32](t) }
func angleReplay[T Float](t *testing.T) {
	for _, c := range []struct {
		name       string
		rows, errs int
		f          func(T, T) (T, error)
	}{{"brewster_angle", 16, 8, BrewsterAngle[T]}, {"critical_angle", 17, 12, CriticalAngle[T]}} {
		r := replay2(t, "fixtures/values", c.name, c.f)
		want := c.errs
		if is32[T]() && c.name == "critical_angle" {
			want++
		}
		require(t, r.Rows == c.rows && r.ErrorRows == want, "angle counts")
	}
	r := replay3(t, "fixtures/values", "refraction_angle", RefractionAngle[T])
	require(t, r.Rows == 43 && r.ErrorRows == 21, "refraction counts")
	total := 0
	for _, name := range []string{"tir_phase_shifts", "tir_phase_difference", "penetration_depth"} {
		r := replay[T](t, "data/tir", name, func(v string, a []T) (T, error) {
			switch name {
			case "tir_phase_shifts":
				x, e := TirPhaseShifts(a[0], a[1], a[2])
				if v == "p" {
					return x[1], e
				}
				return x[0], e
			case "tir_phase_difference":
				return TirPhaseDifference(a[0], a[1], a[2])
			default:
				return PenetrationDepth(a[0], a[1], a[2], a[3])
			}
		})
		total += r.Rows
	}
	require(t, total == 146, "TIR counts")
}

func TestBrewsterAngleProperties(t *testing.T) {
	angleProperties[float64](t)
	angleProperties[float32](t)
}

func angleProperties[T Float](t *testing.T) {
	for _, p := range [][2]T{{1, 1.5}, {1.5, 1}, {1, 1}, {2.4, 1.38}, {4.15, 1}} {
		a := must(BrewsterAngle(p[0], p[1]))
		b := must(BrewsterAngle(p[1], p[0]))
		require(t, math.Abs(float64(a+b-T(math.Pi/2))) <= 4*eps[T](), "complementary Brewster angles")
	}
}

func TestCriticalAngleAndBrewsterReflectance(t *testing.T) {
	c := must(CriticalAngle(1.5, 1.0))
	r := must(RefractionAngle(1.5, 1.0, c))
	require(t, math.Abs(r-math.Pi/2) < 1e-7, "critical refraction")
	a := must(BrewsterAngle(1.0, 1.5))
	xi := math.Sin(a)
	q1 := math.Sqrt(1 - xi*xi)
	q2 := math.Sqrt(2.25 - xi*xi)
	rp := (2.25*q1 - q2) / (2.25*q1 + q2)
	require(t, rp*rp < 1e-28, "zero p reflectance")
	_, e := CriticalAngle(1.0, 1.5)
	require(t, errors.Is(e, ErrNoValue), "no critical angle")
	_, e = RefractionAngle(1.5, 1.0, 1.2)
	require(t, errors.Is(e, ErrNoValue), "TIR")
	_, e = RefractionAngle(1.0, 1.5, 1.6)
	expectError(t, e, "angle")
	for _, f := range []func(float64, float64) (float64, error){BrewsterAngle[float64], CriticalAngle[float64]} {
		_, e = f(math.NaN(), -1)
		expectError(t, e, "incident")
	}
	for _, p := range [][3]float64{{1, 1.5, .3}, {1.5, 1, .3}} {
		b64 := must(BrewsterAngle(p[0], p[1]))
		b32 := must(BrewsterAngle(float32(p[0]), float32(p[1])))
		require(t, math.Abs(float64(b32)/b64-1) < 1e-5, "Brewster f32")
		r64 := must(RefractionAngle(p[0], p[1], p[2]))
		r32 := must(RefractionAngle(float32(p[0]), float32(p[1]), float32(p[2])))
		require(t, math.Abs(float64(r32)/r64-1) < 1e-5, "refraction f32")
	}
	c32 := must(CriticalAngle(float32(1.5), float32(1)))
	require(t, math.Abs(float64(c32)/c-1) < 1e-5, "critical f32")
}

func TestPenetrationDepthAndTirPhases(t *testing.T) {
	for _, a := range [][3]float64{{1.5, 1, 1}, {2.4, 1.46, 1.1}, {4, 1.5, .8}} {
		got := must(TirPhaseShifts(a[0], a[1], a[2]))
		xi := a[0] * math.Sin(a[2])
		q := a[0] * math.Cos(a[2])
		w := math.Sqrt((xi - a[1]) * (xi + a[1]))
		for i := range got {
			u, v := q, w
			if i == 1 {
				u *= a[1] * a[1]
				v *= a[0] * a[0]
			}
			z := complex(u, -v) / complex(u, v)
			require(t, math.Abs(got[i]-math.Atan2(imag(z), real(z))) < 1e-12, "Fresnel phase")
		}
	}
	p := must(TirPhaseShifts(1.51, 1.0, 54.6*math.Pi/180))
	require(t, math.Abs(math.Abs(p[1]-p[0])-math.Pi/4) < .03, "rhomb")
	for _, a := range []float64{math.Asin(1/1.5) + 1e-7, math.Pi/2 - 1e-7} {
		d := must(TirPhaseDifference(1.5, 1.0, a))
		require(t, math.Abs(d) < .01, "phase limits")
	}
	d64 := must(PenetrationDepth(1.5, 1.0, 1.0, 550.0))
	d32 := must(PenetrationDepth(float32(1.5), float32(1), float32(1), float32(550)))
	require(t, math.Abs(float64(d32)/d64-1) < 1e-5, "depth f32")
}
