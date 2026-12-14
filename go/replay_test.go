package thinfilm

import (
	"errors"
	"fmt"
	"math"
	"strconv"
	"strings"
	"testing"

	"ricemath.com/thinfilm/internal/fixture"
)

func num(s string) float64 {
	v, ok, e := fixture.Float(s)
	if e != nil || !ok {
		panic("bad number: " + s)
	}
	return v
}

func opt(s string) (float64, bool) {
	if s == "-" {
		return 0, false
	}
	return num(s), true
}

func args[T Float](s string) []T {
	values := must(fixture.Floats(s, ";"))
	a := make([]T, len(values))
	for i, v := range values {
		a[i] = T(v)
	}
	return a
}
func within(err, bound float64) bool { return err <= bound }
func eps[T Float]() float64          { return float64(epsilon[T]()) }
func pol(v string) Polarization {
	switch strings.Split(v, ".")[0] {
	case "s":
		return PolarizationS
	case "p":
		return PolarizationP
	default:
		panic("no polarization: " + v)
	}
}
func fixtureComplex[T Float](a []T) Complex[T] { return NewComplex(a[0], a[1]) }
func layer[T Float](a []T) Layer[T]            { return NewLayer(fixtureComplex(a), a[2]) }
func layers[T Float](a []T) []Layer[T] {
	if len(a)%3 != 0 {
		panic("a layer list has 3 numbers per layer")
	}
	r := make([]Layer[T], len(a)/3)
	for i := range r {
		r[i] = layer(a[3*i:])
	}
	return r
}

func quarters[T Float](a []T) [4][]T {
	n := len(a) / 4
	return [4][]T{a[:n], a[n : 2*n], a[2*n : 3*n], a[3*n:]}
}

func count[T Float](v T) uint32 {
	n, e := strconv.ParseUint(strconv.FormatFloat(float64(v), 'f', -1, 64), 10, 32)
	if e != nil {
		panic(e)
	}
	return uint32(n)
}

func part[T Float](v string, z Complex[T]) T {
	if strings.HasSuffix(v, "re") {
		return z.Re
	}
	if strings.HasSuffix(v, "im") {
		return z.Im
	}
	panic("not a complex part: " + v)
}

func element[T Float](v string, r []T) T {
	switch v {
	case "psi", "x", "l", "s":
		return r[0]
	case "delta", "y", "a", "c", "p":
		return r[1]
	case "z", "b", "h":
		return r[2]
	default:
		panic("not an element: " + v)
	}
}
func triple[T Float](a []T) [3]T { return [3]T{a[0], a[1], a[2]} }
func closeTo[T Float](a, b T, k float64) bool {
	return within(math.Abs(float64(a)-float64(b)), k*eps[T]()*math.Abs(float64(b)))
}

func must[T any](v T, e error) T {
	if e != nil {
		panic(e)
	}
	return v
}

func require(t *testing.T, ok bool, message string) {
	t.Helper()
	if !ok {
		t.Error(message)
	}
}

func expectError(t *testing.T, e error, name string) {
	t.Helper()
	require(t, errorMatches(e, name), fmt.Sprintf("expected %s, got %v", name, e))
}

func errorMatches(e error, name string) bool {
	if name == "NoValue" {
		return errors.Is(e, ErrNoValue)
	}
	var v *InvalidInputError
	return errors.As(e, &v) && v.Name == strings.TrimPrefix(name, "InvalidInput:")
}

type replayReport struct {
	Rows, ErrorRows, XRows int
	Worst                  float64
}
type replaySink interface {
	Errorf(string, ...any)
	Logf(string, ...any)
}

// replay preserves route O |y-o| <= k*eps*scale and route X bound+|x-o|.
// Zero scale requires exact agreement; NaN fails. Errors match kind and name.
func replay[T Float](t replaySink, path, function string, f func(string, []T) (T, error)) replayReport {
	suffix := ".tsv"
	if is32[T]() {
		suffix = "_f32.tsv"
	}
	var table *fixture.Table
	var e error
	if strings.HasPrefix(path, "fixtures/") {
		table, e = fixture.Read("testdata/" + path + suffix)
	} else {
		// Repository data routes run with a testing.T; capture tests use local fixtures.
		tt, ok := t.(*testing.T)
		if !ok {
			t.Errorf("repository data route %q needs a *testing.T", path)
			return replayReport{}
		}
		table, e = fixture.ReadFS(repoDir(tt, "tests"), path+suffix)
	}
	if e != nil {
		t.Errorf("failed rows: %v", e)
		return replayReport{}
	}
	col := func(row []string, name string) string {
		i := table.Col(name)
		if i < 0 {
			panic("missing column " + name)
		}
		return row[i]
	}
	r := replayReport{}
	failures := []string{}
	for _, row := range table.Rows {
		if col(row, "function") != function {
			continue
		}
		r.Rows++
		v, a := col(row, "variant"), col(row, "args")
		got, e := f(v, args[T](a))
		at := fmt.Sprintf("%s %s %s args=%s", path, function, v, a)
		want := col(row, "error")
		if want != "-" {
			r.ErrorRows++
			if !errorMatches(e, want) {
				failures = append(failures, fmt.Sprintf("%s expected %s got %v", at, want, e))
			}
			continue
		}
		failures = replayValue(got, e, at, row, col, &r, failures)
	}
	if r.Rows == 0 {
		failures = append(failures, "no rows of "+function)
	}
	if len(failures) > 0 {
		t.Errorf("failed rows: %s", strings.Join(failures, "\n"))
	}
	t.Logf("%s %s %T: %+v", path, function, *new(T), r)
	return r
}

func replayValue[T Float](got T, e error, at string, row []string, col func([]string, string) string, r *replayReport, failures []string) []string {
	o := num(col(row, "o"))
	if e != nil {
		failures = append(failures, fmt.Sprintf("%s expected %g got %v", at, o, e))
		return failures
	}
	y := float64(got)
	unit := eps[T]() * num(col(row, "scale"))
	bound := num(col(row, "k")) * unit
	err := math.Abs(y - o)
	if unit > 0 {
		r.Worst = math.Max(r.Worst, err/unit)
	}
	if !within(err, bound) {
		failures = append(failures, fmt.Sprintf("%s route O got %.17g oracle %.17g error %g bound %g", at, y, o, err, bound))
	}
	if x, ok := opt(col(row, "x")); ok {
		r.XRows++
		if !within(math.Abs(y-x), bound+math.Abs(x-o)) {
			failures = append(failures, at+" route X")
		}
	}
	return failures
}

func replay2[T Float](t replaySink, path, name string, f func(T, T) (T, error)) replayReport {
	return replay[T](t, path, name, func(_ string, a []T) (T, error) { return f(a[0], a[1]) })
}

func replay3[T Float](t replaySink, path, name string, f func(T, T, T) (T, error)) replayReport {
	return replay[T](t, path, name, func(_ string, a []T) (T, error) { return f(a[0], a[1], a[2]) })
}

type replayCapture struct{ messages []string }

func (c *replayCapture) Errorf(s string, a ...any) {
	c.messages = append(c.messages, fmt.Sprintf(s, a...))
}
func (*replayCapture) Logf(string, ...any) {}
func TestReplayRejectsWrongResults(t *testing.T) {
	for _, factor := range []float64{1 + 1e-6, 1 + 0x1p-40} {
		c := &replayCapture{}
		replay2(c, "fixtures/values", "brewster_angle", func(a, b float64) (float64, error) { v, e := BrewsterAngle(a, b); return v * factor, e })
		require(t, len(c.messages) == 1 && strings.HasPrefix(c.messages[0], "failed rows"), "mutation must fail")
	}
	c := &replayCapture{}
	replay2(c, "fixtures/values", "missing", BrewsterAngle[float64])
	require(t, len(c.messages) == 1, "missing function must fail")
}

func TestReplayHelpers(t *testing.T) {
	require(t, pol("s.re") == PolarizationS && pol("p") == PolarizationP, "polarization")
	require(t, part("re", fixtureComplex([]float64{1, -2})) == 1 && part("p.im", fixtureComplex([]float32{1, -2})) == -2, "complex parts")
	require(t, len(layers([]float64{1.5, 0, 10, 2, .1, 5})) == 2 && layer([]float32{1.5, 0, 10}).Thickness == 10, "layers")
	require(t, count(float32(2000)) == 2000 && len(quarters([]float64{1, 2, 3, 4})[3]) == 1, "slice and count")
	require(t, !within(math.NaN(), 1) && within(0, 0) && closeTo(1.0, 1.0, 0), "NaN and zero bounds")
	require(t, !errorMatches(&InvalidInputError{Name: "angle"}, "InvalidInput:incident") && !errorMatches(ErrNoValue, "InvalidInput:angle"), "error name and kind")
}
