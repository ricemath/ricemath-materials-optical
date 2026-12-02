package materialsoptical

import (
	"errors"
	"math"
	"testing"
)

// errName gives the input name of an InvalidInputError, "NoValue", or "none".
func errName(err error) string {
	var in *InvalidInputError
	switch {
	case err == nil:
		return "none"
	case errors.As(err, &in):
		return in.Name
	case errors.Is(err, ErrNoValue):
		return "NoValue"
	}
	return "other"
}

func bits[T Float](x T) uint64 { return math.Float64bits(float64(x)) }

func polyRow[T Float](a []T, _ string) (out[T], error) {
	y, e := Polynomial(a[0], a[1], rowsOf[T, [2]T](a[2:]))
	return one(y), e
}

func formula4Row[T Float](a []T, _ string) (out[T], error) {
	y, e := Formula4(a[0], [17]T(a[1:]))
	return one(y), e
}

func TestPolynomialReplays(t *testing.T) {
	replayFunction[float64](t, "polynomial", report{Rows: 19, ErrorRows: 9, XRows: 10}, polyRow[float64])
	replayFunction[float32](t, "polynomial", report{Rows: 19, ErrorRows: 9, XRows: 10}, polyRow[float32])
}

func TestFormula4Replays(t *testing.T) {
	replayFunction[float64](t, "formula4", report{Rows: 20, ErrorRows: 8, XRows: 12}, formula4Row[float64])
	replayFunction[float32](t, "formula4", report{Rows: 20, ErrorRows: 9, XRows: 11}, formula4Row[float32])
}

func TestPolynomialNonpositiveSquaresHaveNoValue(t *testing.T) {
	_, e := Polynomial[float32](1, -1, nil)
	var c [17]float64
	_, e2 := Formula4(1, c)
	require(t, errName(e) == "NoValue" && errName(e2) == "NoValue", e, e2)
}

func TestPolynomialValidationPrecedesCalculationInSignatureOrder(t *testing.T) {
	nan, inf, mx := math.NaN(), math.Inf(1), math.MaxFloat64
	_, e1 := Polynomial(nan, nan, [][2]float64{{nan, 0}})
	_, e2 := Polynomial(1, nan, [][2]float64{{nan, 0}})
	_, e3 := Polynomial(2, 1, [][2]float64{{1, mx}, {0, nan}})
	_, e4 := Polynomial(1, 1, [][2]float64{{inf, 1}})
	require(t, errName(e1) == "lambda" && errName(e2) == "a" && errName(e3) == "terms" && errName(e4) == "terms", e1, e2, e3, e4)
	var in *InvalidInputError
	require(t, errors.As(e3, &in) && errors.Is(e3, ErrInvalidInput) && in.Name == "terms", e3)
	var c [17]float64
	c[1], c[3], c[4], c[16] = 1, 1, 2, nan
	_, f1 := Formula4(nan, c)
	_, f2 := Formula4(1, c) // the pole must not hide an invalid coefficient
	c[16], c[7] = 0, -1
	_, f3 := Formula4(1, c)
	require(t, errName(f1) == "lambda" && errName(f2) == "c" && errName(f3) == "c", f1, f2, f3)
}

func polyDerivModel[T Float](name string, a []T) ([3]T, T, error) {
	if name == "polynomial_derivatives" {
		terms := rowsOf[T, [2]T](a[2:])
		base, _ := Polynomial(a[0], a[1], terms)
		y, e := PolynomialDerivatives(a[0], a[1], terms)
		return y, base, e
	}
	c := [17]T(a[1:])
	base, _ := Formula4(a[0], c)
	y, e := Formula4Derivatives(a[0], c)
	return y, base, e
}

func replayPolynomialDerivatives[T Float](t *testing.T, want map[string][3]int) {
	file := forType[T]("polynomial_derivatives_f32.tsv", "polynomial_derivatives.tsv")
	got := replayCounts(t, file, func(name string, a []T) (out[T], error) {
		y, base, e := polyDerivModel(name, a)
		require(t, e != nil || bits(y[0]) == bits(base), name, a, y, base)
		return three(y), e
	})
	require(t, len(got) == 2 && got["polynomial_derivatives"] == want["polynomial_derivatives"] && got["formula4_derivatives"] == want["formula4_derivatives"], got)
}

func TestPolynomialDerivativesFixtureRoutesF64AndF32(t *testing.T) {
	replayPolynomialDerivatives[float64](t, map[string][3]int{"polynomial_derivatives": {15, 13, 15}, "formula4_derivatives": {14, 24, 14}})
	replayPolynomialDerivatives[float32](t, map[string][3]int{"polynomial_derivatives": {14, 14, 14}, "formula4_derivatives": {13, 25, 13}})
}

