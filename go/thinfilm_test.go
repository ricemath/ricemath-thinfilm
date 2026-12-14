package thinfilm

import (
	"errors"
	"fmt"
	"math"
	"os"
	"path/filepath"
	"reflect"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-thinfilm-rust/go/internal/fixture"
)

func TestModulePath(t *testing.T) {
 // Given this module, when its declaration is read, then it uses the owner-selected path.
 data := must(os.ReadFile("go.mod"))
 if !strings.HasPrefix(string(data), "module ricemath.com/thinfilm\n") {
  t.Fatal("module path must be ricemath.com/thinfilm")
 }
}

func TestVersion(t *testing.T) {
	data, err := os.ReadFile("../Cargo.toml")
	if err != nil {
		t.Fatal(err)
	}
	if !strings.Contains(string(data), "version = \""+Version+"\"") {
		t.Fatal("version differs from Cargo.toml")
	}
}

func TestErrors(t *testing.T) {
	invalid := &InvalidInputError{Name: "wavelength", Reason: "must be finite"}
	noValue := &NoValueError{Reason: "the result is not a finite value of the type"}
	for _, tc := range []struct {
		err, own, other error
		text            string
	}{
		{invalid, ErrInvalidInput, ErrNoValue, "invalid input wavelength: must be finite"},
		{noValue, ErrNoValue, ErrInvalidInput, "no value: the result is not a finite value of the type"},
	} {
		wrapped := fmt.Errorf("wrapped: %w", tc.err)
		if !errors.Is(wrapped, tc.own) || errors.Is(wrapped, tc.other) || errors.Is(wrapped, errors.New("unrelated")) {
			t.Fatal("incorrect error identity")
		}
		if tc.err.Error() != tc.text {
			t.Fatalf("error text: %s", tc.err)
		}
	}
	var gotInvalid *InvalidInputError
	if !errors.As(fmt.Errorf("wrapped: %w", invalid), &gotInvalid) || *gotInvalid != *invalid {
		t.Fatal("invalid input fields lost")
	}
	var gotNoValue *NoValueError
	if !errors.As(fmt.Errorf("wrapped: %w", noValue), &gotNoValue) || *gotNoValue != *noValue {
		t.Fatal("no value fields lost")
	}
}

func TestFixtures(t *testing.T) {
	for _, tc := range []struct {
		name string
		rows int
	}{{"values.tsv", 3523}, {"values_f32.tsv", 3435}} {
		table, err := fixture.Read(filepath.Join("..", "tests", "fixtures", tc.name))
		if err != nil {
			t.Fatal(err)
		}
		columns := strings.Split("function\tvariant\targs\terror\to\to_dec\tscale\tk\tx", "\t")
		if len(table.Rows) != tc.rows || !reflect.DeepEqual(table.Columns, columns) {
			t.Fatalf("wrong table: %s", tc.name)
		}
		for i, name := range columns {
			if table.Col(name) != i {
				t.Fatalf("column %s", name)
			}
		}
		if table.Col("absent") != -1 {
			t.Fatal("missing column found")
		}
	}
}

func TestFixtureReadErrors(t *testing.T) {
	path := filepath.Join(t.TempDir(), "table.tsv")
	for _, data := range []string{"a\tb\n1\n", "a\tb\n1\t2\t3\n", "# no header\n"} {
		if err := os.WriteFile(path, []byte(data), 0o600); err != nil {
			t.Fatal(err)
		}
		if _, err := fixture.Read(path); err == nil {
			t.Fatal("invalid table accepted")
		}
	}
	if _, err := fixture.Read(filepath.Join(t.TempDir(), "absent")); err == nil {
		t.Fatal("missing file accepted")
	}
}

func TestFixtureNumbers(t *testing.T) {
	for _, field := range []string{"1.25", "nan", "inf", "-inf", "-", "bad"} {
		value, ok, err := fixture.Float(field)
		switch field {
		case "1.25":
			if err != nil || !ok || value != 1.25 {
				t.Fatal(field)
			}
		case "nan":
			if err != nil || !ok || !math.IsNaN(value) {
				t.Fatal(field)
			}
		case "inf", "-inf":
			if err != nil || !ok || !math.IsInf(value, 0) || math.Signbit(value) != (field == "-inf") {
				t.Fatal(field)
			}
		case "-":
			if err != nil || ok {
				t.Fatal(field)
			}
		case "bad":
			if err == nil {
				t.Fatal("bad number accepted")
			}
		}
	}
}

func TestFixtureLists(t *testing.T) {
	values, err := fixture.Floats("1;2", ";")
	if err != nil || !reflect.DeepEqual(values, []float64{1, 2}) {
		t.Fatal("list parsing")
	}
	values, err = fixture.Floats("-", ";")
	if err != nil || len(values) != 0 {
		t.Fatal("missing list")
	}
	for _, field := range []string{"bad", "1;-"} {
		if _, err := fixture.Floats(field, ";"); err == nil {
			t.Fatal("invalid list accepted")
		}
	}
}
