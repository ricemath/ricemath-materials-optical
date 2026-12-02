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

func TestPolynomialValidationPrecedesCalculationInSignatureOrder(t *testing.T) {
	nan, inf := math.NaN(), math.Inf(1)
	_, e1 := Polynomial(nan, nan, [][2]float64{{nan, 0}})
	_, e2 := Polynomial(1, nan, [][2]float64{{nan, 0}})
	_, e3 := Polynomial(1, 1, [][2]float64{{inf, 1}})
	require(t, errName(e1) == "lambda" && errName(e2) == "a" && errName(e3) == "terms", e1, e2, e3)
	var in *InvalidInputError
	require(t, errors.As(e3, &in) && errors.Is(e3, ErrInvalidInput) && in.Name == "terms", e3)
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

func derivativeIndexReplays[T Float](t *testing.T) {
	for _, name := range []string{"polynomial", "formula4"} {
		want := report{Rows: 19, ErrorRows: 9, XRows: 10}
		if name == "formula4" {
			want = report{Rows: 20, ErrorRows: forType[T](9, 8), XRows: forType[T](11, 12)}
		}
		replayFunction(t, name, want, func(a []T, _ string) (out[T], error) {
			y, _, e := polyDerivModel(name+"_derivatives", a)
			return one(y[0]), e
		})
	}
}

func TestPolynomialDerivativesIndexReplays(t *testing.T) {
	derivativeIndexReplays[float64](t)
	derivativeIndexReplays[float32](t)
}

func polynomialProperties[T Float](t *testing.T) {
	c := [17]T{2.25}
	terms := [][2]T{{0.3, -2}, {-0.05, 0.5}, {0.02, 2}, {0.001, 4}}
	for _, lambda := range []T{0.5, 1, 2, 4} {
		n, e := Formula4(lambda, c)
		require(t, e == nil && bits(n) == bits(1.5), lambda, n, e)
	}
	for i, row := range terms {
		c[9+2*i], c[10+2*i] = row[0], row[1]
	}
	for _, lambda := range []T{0.5, 1, 2, 4} {
		n, e1 := Formula4(lambda, c)
		p, e2 := Polynomial(lambda, c[0], terms)
		require(t, e1 == nil && e2 == nil && abs(n-p) <= 8*epsilon[T]()*p, lambda, n, p)
	}
}

func TestPolynomialConstantAndPowerTermsReduceInBothTypes(t *testing.T) {
	polynomialProperties[float64](t)
	polynomialProperties[float32](t)
}

func zeroPolynomialTerms[T Float](t *testing.T) {
	c := [17]T{2.25, 0, 0, 2, 2, 0, 0, 2, 2}
	n, e := Formula4(2, c)
	require(t, e == nil && bits(n) == bits(1.5), n, e)
	for _, i := range []int{1, 5} {
		c[i] = 1
		_, e = Formula4(2, c)
		require(t, errName(e) == "NoValue", i, e)
		c[i] = 0
	}
	maximum := fromF64[T](forType[T](float64(math.MaxFloat32), math.MaxFloat64))
	for _, i := range []int{2, 6, 10, 12, 14, 16} {
		c[i] = maximum
	}
	_, e = Formula4(2, c)
	require(t, e == nil, e)
	_, e = Polynomial(2, c[0], [][2]T{{0, maximum}})
	require(t, e == nil, e)
}

func TestPolynomialZeroCoefficientsSkipPolesAndOverflowingPowers(t *testing.T) {
	zeroPolynomialTerms[float64](t)
	zeroPolynomialTerms[float32](t)
}

func invalidPolynomialSquares[T Float](t *testing.T) {
	for _, a := range []T{0, -1} {
		_, e1 := Polynomial(1, a, nil)
		_, e2 := Formula4(1, [17]T{a})
		require(t, errName(e1) == "NoValue" && errName(e2) == "NoValue", a, e1, e2)
	}
	maximum := fromF64[T](forType[T](float64(math.MaxFloat32), math.MaxFloat64))
	_, e := Polynomial(2, 1, [][2]T{{1, maximum}})
	require(t, errName(e) == "NoValue", e)
}

func TestPolynomialNonpositiveAndOverflowingSquaresHaveNoValue(t *testing.T) {
	invalidPolynomialSquares[float64](t)
	invalidPolynomialSquares[float32](t)
}

func tinyPolynomialPowers[T Float](t *testing.T) {
	lambda := fromF64[T](forType[T](0x1p-126, 0x1p-1022))
	terms := [][2]T{{0.25, 0}, {0.5, 1}}
	y, e1 := PolynomialDerivatives(lambda, 1, terms)
	n, e2 := Polynomial(lambda, 1, terms)
	c := [17]T{1, 0, 0, 0, 0, 0, 0, 0, 0, 0.25, 0, 0.5, 1}
	z, e3 := Formula4Derivatives(lambda, c)
	require(t, e1 == nil && e2 == nil && e3 == nil && bits(y[0]) == bits(n) && y[1] > 0, y, n, e1, e2, e3)
	for i := range y {
		require(t, bits(y[i]) == bits(z[i]), y, z)
	}
}

func TestPolynomialDerivativesConstantAndLinearAtTinyWavelength(t *testing.T) {
	tinyPolynomialPowers[float64](t)
	tinyPolynomialPowers[float32](t)
}

func TestPolynomialDerivativesCentralDifferences(t *testing.T) {
	for _, name := range []string{"polynomial_derivatives", "formula4_derivatives"} {
		for _, lambda := range []float64{0.4, 0.7, 1.2, 2} {
			a := []float64{lambda, 2.2, 0.01, -2, 0.0004, -4, 0.002, 2}
			if name == "formula4_derivatives" {
				a = []float64{lambda, 2.2, 0.01, 1, 0.03, 2, 0.02, 0.5, 0.02, 2, 0.01, 2, 0.001, -2, 0.002, 1.5, 0.001, 3}
			}
			y, _, e := polyDerivModel(name, a)
			require(t, e == nil, e)
			h := lambda * 1e-4
			a[0] = lambda + h
			_, plus, ep := polyDerivModel(name, a)
			a[0] = lambda - h
			_, minus, em := polyDerivModel(name, a)
			require(t, ep == nil && em == nil, ep, em)
			require(t, math.Abs((plus-minus)/(2*h)-y[1]) <= 1e-5*math.Abs(y[1]), name, lambda, y)
			require(t, math.Abs((plus-2*y[0]+minus)/(h*h)-y[2]) <= 1e-4*math.Abs(y[2]), name, lambda, y)
		}
	}
}

func TestFormula4ValidationPrecedesPoles(t *testing.T) {
	c := [17]float64{0, 1, 0, 1, 2}
	c[16] = math.NaN()
	_, e1 := Formula4(math.NaN(), c)
	_, e2 := Formula4(1, c)
	c[16], c[7] = 0, -1
	_, e3 := Formula4(1, c)
	_, e4 := Polynomial(2, 1, [][2]float64{{1, math.MaxFloat64}, {0, math.NaN()}})
	require(t, errName(e1) == "lambda" && errName(e2) == "c" && errName(e3) == "c" && errName(e4) == "terms", e1, e2, e3, e4)
}
