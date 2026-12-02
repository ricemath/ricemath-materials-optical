package materialsoptical_test

import (
	"errors"
	"fmt"

	materialsoptical "github.com/ricemath/ricemath-materials-optical-rust/go"
)

// The inputs below are the first good rows of each function in values.tsv.
func ExampleBrendelBormann() {
	// docs:start
	eps, err := materialsoptical.BrendelBormann(0.3, 9.0, 0.8, 0.05, [][4]float64{{0.03, 0.9, 0.2, 0.3}, {0.1, 2.5, 0.8, 0.6}})
	if err != nil {
		fmt.Printf("error: %v\n", err)
		return
	}
	fmt.Printf("eps = %.10g %.10g\n", eps.Re, eps.Im)
	// docs:end

	// Output:
	// eps = -693.5912291 119.1607215
}

func ExampleCauchy() {
	n, err := materialsoptical.Cauchy(0.4, 1.5046, [][2]float64{{0.0042, -2.0}, {0.0001, -4.0}})
	if err != nil {
		fmt.Printf("error: %v\n", err)
		return
	}
	fmt.Printf("n = %.10g\n", n)
	// Output:
	// n = 1.53475625
}

func ExampleGas() {
	n, err := materialsoptical.Gas(0.25, 0.0, [][2]float64{{0.05792105, 238.0185}, {0.00167917, 57.362}})
	if err != nil {
		fmt.Printf("error: %v\n", err)
		return
	}
	fmt.Printf("n = %.10g\n", n)
	// Output:
	// n = 1.000301481
}

func ExampleNkFromPermittivity() {
	nk, err := materialsoptical.NkFromPermittivity(materialsoptical.NewComplex(2.25, 0.0))
	if err != nil {
		fmt.Printf("error: %v\n", err)
		return
	}
	fmt.Printf("n k = %.10g %.10g\n", nk.Re, nk.Im)
	// Output:
	// n k = 1.5 0
}

// The first Sellmeier NoValue row in values.tsv lies inside a resonance band.
func Example_errors() {
	// docs:start
	_, err := materialsoptical.Sellmeier(0.11624139989174176, 0.0, [][2]float64{{1.0, 0.1162414}})
	fmt.Printf("no value: %t\n", errors.Is(err, materialsoptical.ErrNoValue))
	var detail *materialsoptical.NoValueError
	if errors.As(err, &detail) {
		fmt.Printf("reason: %s\n", detail.Reason)
		fmt.Printf("error: %v\n", err)
	}
	// docs:end

	// Output:
	// no value: true
	// reason: n^2 is not greater than 0: no real refractive index
	// error: no value: n^2 is not greater than 0: no real refractive index
}
