package thinfilm_test

import (
	"errors"
	"fmt"

	thinfilm "github.com/ricemath/ricemath-thinfilm-rust/go"
)

// Each example uses the first matching row of tests/fixtures/values.tsv.
func ExampleBrewsterAngle() {
	// docs:start
	angle, err := thinfilm.BrewsterAngle(1.0, 1.5)
	if err != nil {
		panic(err)
	}
	fmt.Printf("Brewster angle: %.10g rad\n", angle)
	// docs:end

	// Output:
	// Brewster angle: 0.9827937232 rad
}

func ExampleNormalIndex() {
	q, err := thinfilm.NormalIndex(thinfilm.ComplexReal(1.0), 0.0)
	if err != nil {
		panic(err)
	}
	fmt.Printf("Normal index: %.10g %+.10gi\n", q.Re, q.Im)

	// Output:
	// Normal index: 1 +0i
}

func ExampleInternalTransmittance() {
	layer := thinfilm.NewLayer(thinfilm.ComplexReal(1.5), 0.0)
	transmittance, err := thinfilm.InternalTransmittance(layer, 0.0, 500.0)
	if err != nil {
		panic(err)
	}
	fmt.Printf("Internal transmittance: %.10g\n", transmittance)

	// Output:
	// Internal transmittance: 1
}

func ExampleStackReflection() {
	r, err := thinfilm.StackReflection(thinfilm.PolarizationS, 1.0,
		[]thinfilm.Layer[float64]{}, thinfilm.ComplexReal(1.5), 550.0, 0.0)
	if err != nil {
		panic(err)
	}
	fmt.Printf("Stack reflection: %.10g %+.10gi\n", r.Re, r.Im)

	// Output:
	// Stack reflection: -0.2 +0i
}

func Example_errors() {
	// docs:start
	_, err := thinfilm.NormalIndex(thinfilm.ComplexReal(0.0), 0.5)
	fmt.Printf("Invalid input: %t\n", errors.Is(err, thinfilm.ErrInvalidInput))
	var detail *thinfilm.InvalidInputError
	if errors.As(err, &detail) {
		fmt.Printf("Argument: %s; reason: %s\n", detail.Name, detail.Reason)
	}
	fmt.Printf("Error: %v\n", err)
	// docs:end

	// Output:
	// Invalid input: true
	// Argument: index; reason: must be greater than 0
	// Error: invalid input index: must be greater than 0
}
