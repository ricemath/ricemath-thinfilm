package thinfilm

import (
	"errors"
	"math"
	"strings"
	"testing"
)

func near(a, b float64) bool { return math.Abs(a-b) <= 1e-12*(1+math.Abs(b)) }

// Given inputs and a gradient, When propagation runs, Then the variance is the double sum.
func TestUncertainPropagateIndependentCorrelatedExact(t *testing.T) {
	g := []float64{2, -3, 5}
	u := []float64{0.1, 0.2, 0.3}
	got, err := Deviation(g, u, nil, nil)
	if err != nil || !near(got, math.Sqrt(0.04+0.36+2.25)) {
		t.Fatalf("identity: %v %v", got, err)
	}
	r := [][]float64{{1, 0.5, -0.25}, {0.5, 1, 0.1}, {-0.25, 0.1, 1}}
	want := 0.0
	for i := range g {
		for j := range g {
			want += g[i] * g[j] * u[i] * u[j] * r[i][j]
		}
	}
	got, err = Deviation(g, u, r, nil)
	if err != nil || !near(got, math.Sqrt(want)) {
		t.Fatalf("correlated: %v %v want %v", got, err, math.Sqrt(want))
	}
	got, err = Deviation(g, []float64{0, 0, 0}, nil, nil)
	if err != nil || got != 0 {
		t.Fatalf("exact: %v %v", got, err)
	}
	// An exact input with an infinite slope adds nothing.
	got, err = Deviation([]float64{math.Inf(1), 1}, []float64{0, 0.5}, nil, nil)
	if err != nil || !near(got, 0.5) {
		t.Fatalf("exact inf slope: %v %v", got, err)
	}
	for _, bad := range [][][]float64{
		{{1, 0.5}, {0.4, 1}}, {{1, 2}, {2, 1}}, {{2, 0}, {0, 1}}, {{1, 0}}, {{1, math.NaN()}, {math.NaN(), 1}},
	} {
		if _, err = Deviation([]float64{1, 1}, []float64{1, 1}, bad, nil); !errors.Is(err, ErrInvalidInput) {
			t.Fatalf("matrix %v accepted", bad)
		}
	}
	// Rank one is permitted.
	if got, err = Deviation([]float64{1, 1}, []float64{1, 1}, [][]float64{{1, 1}, {1, 1}}, nil); err != nil || !near(got, 2) {
		t.Fatalf("rank one: %v %v", got, err)
	}
}

// Given a bad standard deviation, When validation runs, Then the error names std_dev.
func TestUncertainRejectInvalidStdDev(t *testing.T) {
	for _, sd := range []float64{-1, math.Inf(1), math.NaN()} {
		_, err := NewMeasured(1.0, sd)
		var b *BadStdDevError
		if !errors.As(err, &b) || !strings.Contains(err.Error(), "std_dev") || !errors.Is(err, ErrInvalidInput) {
			t.Fatalf("constructor %v: %v", sd, err)
		}
		_, err = Deviation([]float64{1}, []float64{sd}, nil, []string{"x"})
		if !errors.As(err, &b) || b.Input != "x" || !strings.Contains(err.Error(), "std_dev") {
			t.Fatalf("deviation %v: %v", sd, err)
		}
	}
	m, err := NewMeasured(float32(2), 0)
	if err != nil || m.Value != 2 || Exact(3.0).StdDev != 0 {
		t.Fatal("valid construction failed")
	}
}

// Given a permitted range, When nominal is outside or only 2 sigma crosses, Then error or warning.
func TestUncertainRangeErrorsAndWarnings(t *testing.T) {
	rg := []*Range[float64]{{Min: 0, HasMin: true}}
	names := []string{"n"}
	if _, err := CheckRanges([]float64{-0.1}, []float64{0.01}, rg, names); !errors.Is(err, ErrInvalidInput) {
		t.Fatalf("outside: %v", err)
	}
	w, err := CheckRanges([]float64{0.15}, []float64{0.1}, rg, names)
	if err != nil || w == nil || w.Kind != "near_limit" || w.Input != "n" {
		t.Fatalf("near: %v %v", w, err)
	}
	res, err := Output(1.0, []float64{1}, []float64{0.1}, nil, w, false, names)
	if err != nil || res.Err != nil || !strings.Contains(res.String(), "near_limit: n") {
		t.Fatalf("string: %v %v", res, err)
	}
	if w, err = CheckRanges([]float64{1}, []float64{0.1}, rg, names); err != nil || w != nil {
		t.Fatalf("clear: %v %v", w, err)
	}
	if w = must(CheckRanges([]float64{0.1}, []float64{0}, rg, names)); w != nil {
		t.Fatal("exact input warned")
	}
}

// Given seams near their branches, When the step is small, Then the largest side wins with u + s.
func TestUncertainCornersLinkedInputs(t *testing.T) {
	cands := [][]float64{{1, 0}, {3, 4}, {0, 2}, {-1, 1}}
	u := []float64{0.1, 0.1}
	res, err := Corners(7.0, cands, u, nil, 0.0001, "high", nil)
	best := math.Hypot(0.3, 0.4)
	if err != nil || res.Err != nil || res.Warning == nil || res.Warning.Kind != "near_limit" || res.Warning.Input != "high" {
		t.Fatalf("corner: %+v %v", res, err)
	}
	if !near(res.StdDev, best+0.0001) {
		t.Fatalf("std %v", res.StdDev)
	}
	if !near(res.Gradient[0], 3*(best+0.0001)/best) {
		t.Fatalf("gradient %v", res.Gradient)
	}
	// Linked inputs: a full correlation changes which side wins.
	r := [][]float64{{1, 1}, {1, 1}}
	res = must(Corners(7.0, [][]float64{{1, -1}, {1, 1}}, u, r, 0, "s", nil))
	if !near(res.StdDev, 0.2) || res.Gradient[1] != 1 {
		t.Fatalf("linked %+v", res)
	}
	// Exact inputs: no division by zero.
	res = must(Corners(7.0, cands, []float64{0, 0}, nil, 0, "high", nil))
	if res.Err != nil || res.StdDev != 0 || res.Gradient[0] != 1 || math.IsNaN(res.Gradient[1]) {
		t.Fatalf("exact %+v", res)
	}
}

// Given a step above 0.01 u, When outputs are evaluated, Then they are unavailable.
func TestUncertainJumpUnavailable(t *testing.T) {
	u := []float64{0.1}
	jump, err := Corners(1.0, [][]float64{{2}}, u, nil, 0.0021, "edge", nil)
	if err != nil || jump.Err == nil || !math.IsNaN(jump.Value) || !math.IsNaN(jump.StdDev) {
		t.Fatalf("jump %+v %v", jump, err)
	}
	var ue *UnavailableError
	if !errors.As(jump.Err, &ue) || !strings.Contains(ue.Reason, "edge") {
		t.Fatalf("reason %v", jump.Err)
	}
	ok := Result[float64]{Value: 1, StdDev: 0.1}
	out, err := Available(jump, ok)
	if err != nil || out[1].Err != nil || out[0].Err == nil {
		t.Fatalf("partial %v", err)
	}
	if _, err = Available(jump, jump); !errors.Is(err, ErrNoValue) {
		t.Fatalf("all unavailable: %v", err)
	}
	// A nonfinite slope on an uncertain input is unavailable; on an exact input only if full.
	g := []float64{math.Inf(1), 1}
	r := must(Output(1.0, g, []float64{0.1, 0.1}, nil, nil, false, []string{"a", "b"}))
	if r.Err == nil {
		t.Fatal("inf slope accepted")
	}
	r = must(Output(1.0, g, []float64{0, 0.1}, nil, nil, false, nil))
	if r.Err != nil || r.Gradient[0] != 0 {
		t.Fatalf("exact inf slope %+v", r)
	}
	r = must(Output(1.0, g, []float64{0, 0.1}, nil, nil, true, nil))
	if r.Err == nil {
		t.Fatal("full gradient not enforced")
	}
}
