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
func maxOf[T Float]() T        { return fromF64[T](forType[T](math.MaxFloat32, math.MaxFloat64)) }
func tinyOf[T Float]() T       { return fromF64[T](forType[T](0x1p-126, 0x1p-1022)) }
func vals[T Float](v ...float64) []T {
	return mapValues(v, fromF64[T])
}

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

func constantAndPower[T Float](t *testing.T) {
	var c [17]T
	c[0] = 2.25
	lambdas := vals[T](0.5, 1, 2, 4)
	for _, l := range lambdas {
		n, e := Formula4(l, c)
		require(t, e == nil && bits(n) == bits(1.5), l, n, e)
	}
	pairs := [][2]T{{0.3, -2}, {-0.05, 0.5}, {0.02, 2}, {0.001, 4}}
	for i, p := range pairs {
		c[9+2*i], c[10+2*i] = p[0], p[1]
	}
	for _, l := range lambdas {
		n, e1 := Formula4(l, c)
		p, e2 := Polynomial(l, c[0], pairs)
		require(t, e1 == nil && e2 == nil && abs(n-p) <= 8*epsilon[T]()*p, l, n, p)
	}
}

func TestFormula4ConstantAndPowerTermsReduceInBothTypes(t *testing.T) {
	constantAndPower[float64](t)
	constantAndPower[float32](t)
}

func zeroTerms[T Float](t *testing.T) {
	var c [17]T
	c[0], c[3], c[4], c[7], c[8] = 2.25, 2, 2, 2, 2
	n, e := Formula4[T](2, c) // both rational terms at a pole, both coefficients zero
	require(t, e == nil && bits(n) == bits(1.5), n, e)
	for _, i := range []int{1, 5} {
		c[i] = 1
		_, e = Formula4[T](2, c)
		require(t, errName(e) == "NoValue", i, e)
		c[i] = 0
	}
	for _, i := range []int{2, 6, 10, 12, 14, 16} {
		c[i] = maxOf[T]()
	}
	_, e = Formula4[T](2, c)
	_, e2 := Polynomial[T](2, c[0], [][2]T{{0, maxOf[T]()}})
	require(t, e == nil && e2 == nil, e, e2)
}

func TestFormula4ZeroCoefficientsSkipPolesAndOverflowingPowers(t *testing.T) {
	zeroTerms[float64](t)
	zeroTerms[float32](t)
}

func invalidSquares[T Float](t *testing.T) {
	for _, a := range []T{0, -1} {
		_, e := Polynomial[T](1, a, nil)
		var c [17]T
		c[0] = a
		_, e2 := Formula4[T](1, c)
		require(t, errName(e) == "NoValue" && errName(e2) == "NoValue", a, e, e2)
	}
	_, e := Polynomial[T](2, 1, [][2]T{{1, maxOf[T]()}})
	require(t, errName(e) == "NoValue", e)
}

func TestPolynomialNonpositiveAndOverflowingSquaresHaveNoValue(t *testing.T) {
	invalidSquares[float64](t)
	invalidSquares[float32](t)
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

func tinyPowers[T Float](t *testing.T) {
	tiny, terms := tinyOf[T](), [][2]T{{0.25, 0}, {0.5, 1}}
	y, e := PolynomialDerivatives(tiny, 1, terms)
	n, _ := Polynomial(tiny, 1, terms)
	require(t, e == nil && bits(y[0]) == bits(n) && y[1] > 0, y, e)
	c := [17]T{0: 1, 9: terms[0][0], 10: terms[0][1], 11: terms[1][0], 12: terms[1][1]}
	z, e := Formula4Derivatives(tiny, c)
	require(t, e == nil && y == z, y, z, e)
}

func TestPolynomialDerivativesConstantAndLinearAtTinyWavelength(t *testing.T) {
	tinyPowers[float64](t)
	tinyPowers[float32](t)
}

func TestPolynomialDerivativesCentralDifferences(t *testing.T) {
	for _, name := range []string{"polynomial_derivatives", "formula4_derivatives"} {
		for _, lam := range []float64{0.4, 0.7, 1.2, 2.0} {
			a := []float64{lam, 2.2, 0.01, -2, 0.0004, -4, 0.002, 2}
			if name == "formula4_derivatives" {
				a = []float64{lam, 2.2, 0.01, 1, 0.03, 2, 0.02, 0.5, 0.02, 2, 0.01, 2, 0.001, -2, 0.002, 1.5, 0.001, 3}
			}
			y, _, e := polyDerivModel(name, a)
			h := lam * 1e-4
			a[0] = lam + h
			_, plus, _ := polyDerivModel(name, a)
			a[0] = lam - h
			_, minus, _ := polyDerivModel(name, a)
			require(t, e == nil && math.Abs((plus-minus)/(2*h)-y[1]) <= 1e-5*math.Abs(y[1]), name, lam, "first")
			require(t, math.Abs((plus-2*y[0]+minus)/(h*h)-y[2]) <= 1e-4*math.Abs(y[2]), name, lam, "second")
		}
	}
}
