package materialsoptical

import (
	"math"
	"slices"
	"testing"
)

func termsRow[T Float](f func(T, T, [][2]T) (T, error)) func([]T, string) (out[T], error) {
	return func(a []T, _ string) (out[T], error) {
		y, e := f(a[0], a[1], rowsOf[T, [2]T](a[2:]))
		return one(y), e
	}
}

func TestSellmeierModelsAgree(t *testing.T) {
	terms := [][2]float64{{0.6961663, 0.0684043}, {0.4079426, 0.1162414}, {0.8974794, 9.896161}}
	squared := make([][2]float64, len(terms))
	for i, r := range terms {
		squared[i] = [2]float64{r[0], r[1] * r[1]}
	}
	for _, lambda := range []float64{0.3, 0.6328, 1.55, 3} {
		y, e1 := SellmeierDerivatives(lambda, 0, terms)
		n, e2 := Sellmeier(lambda, 0, terms)
		n2, e3 := Sellmeier2(lambda, 0, squared)
		require(t, e1 == nil && e2 == nil && e3 == nil && bits(y[0]) == bits(n), lambda, e1, e2, e3)
		require(t, math.Abs(n-n2) <= 8*epsilon[float64]()*math.Max(math.Abs(n), math.Abs(n2)), lambda, n, n2)
		h := 1e-5 * lambda
		up, ep := Sellmeier(lambda+h, 0, terms)
		down, em := Sellmeier(lambda-h, 0, terms)
		diff := (up - down) / (2 * h)
		require(t, ep == nil && em == nil && math.Abs(y[1]-diff) <= 1e-6*math.Max(math.Abs(y[1]), math.Abs(diff)), lambda, y, diff)
	}
}

func TestSellmeierDispersionIsNormalAndOrderFree(t *testing.T) {
	terms := [][2]float32{{0.6961663, 0.0684043}, {0.4079426, 0.1162414}, {0.8974794, 9.896161}}
	reversed := slices.Clone(terms)
	slices.Reverse(reversed)
	for _, lambda := range []float32{0.25, 0.5, 1, 2, 5} {
		y, e1 := SellmeierDerivatives(lambda, 0, terms)
		m, e2 := Sellmeier(lambda, 0, reversed)
		require(t, e1 == nil && e2 == nil && y[1] < 0 && abs(y[0]-m) <= 8*epsilon[float32]()*y[0], lambda, y, m)
	}
}

func TestSellmeierInputRulesInSignatureOrder(t *testing.T) {
	for _, row := range []struct {
		lambda, a float64
		terms     [][2]float64
		name      string
	}{
		{math.NaN(), math.NaN(), [][2]float64{{1, -1}}, "lambda"},
		{0, 0, nil, "lambda"},
		{1, math.Inf(1), [][2]float64{{1, -1}}, "a"},
		{1, 0, [][2]float64{{1, -1}}, "terms"},
		{1, 0, [][2]float64{{1, 0.1}, {math.NaN(), 0.1}}, "terms"},
	} {
		_, e := Sellmeier(row.lambda, row.a, row.terms)
		require(t, errName(e) == row.name, row, e)
	}
	_, e1 := Sellmeier2(1, 0, [][2]float64{{1, -1}})
	_, e2 := Sellmeier2(1, 0, [][2]float32{{1, float32(math.NaN())}})
	_, e3 := SellmeierDerivatives[float64](-1, 0, nil)
	_, e4 := Sellmeier[float32](0, 0, nil)
	require(t, e1 == nil && errName(e2) == "terms" && errName(e3) == "lambda" && errName(e4) == "lambda", e1, e2, e3, e4)
}

func TestSellmeierPolesAndBandsHaveNoValue(t *testing.T) {
	for _, row := range []struct {
		lambda, a float64
		terms     [][2]float64
	}{
		{0.5, 0, [][2]float64{{1, 0.5}}},
		{1.01, 0, [][2]float64{{-5, 1}}},
		{1, -1, nil},
	} {
		_, e := Sellmeier(row.lambda, row.a, row.terms)
		require(t, errName(e) == "NoValue", row, e)
	}
	_, e1 := Sellmeier2(0.5, 0, [][2]float64{{1, 0.25}})
	_, e2 := SellmeierDerivatives(1, 0, [][2]float32{{1, 1}})
	require(t, errName(e1) == "NoValue" && errName(e2) == "NoValue", e1, e2)
}

func TestSellmeierExactValues(t *testing.T) {
	n, e1 := Sellmeier[float64](0.6, 3, nil)
	m, e2 := Sellmeier(0.6, 1, [][2]float32{{1, 0}})
	p, e3 := Sellmeier2(2, 0, [][2]float64{{3, 0}})
	y, e4 := SellmeierDerivatives(0.6, 2, [][2]float64{{1, 0}})
	require(t, e1 == nil && e2 == nil && e3 == nil && e4 == nil, e1, e2, e3, e4)
	require(t, bits(n) == bits(2.0) && bits(m) == bits(sqrt(float32(3))) && bits(p) == bits(2.0), n, m, p)
	for i, want := range [3]float64{2, 0, 0} {
		require(t, bits(y[i]) == bits(want), y, i)
	}
}

func TestSellmeierReplays(t *testing.T) {
	replayFunction[float64](t, "sellmeier", report{Rows: 43, ErrorRows: 17, XRows: 23}, termsRow(Sellmeier[float64]))
	replayFunction[float32](t, "sellmeier", report{Rows: 43, ErrorRows: 21, XRows: 22}, termsRow(Sellmeier[float32]))
	replayFunction[float64](t, "sellmeier2", report{Rows: 27, ErrorRows: 11, XRows: 14}, termsRow(Sellmeier2[float64]))
	replayFunction[float32](t, "sellmeier2", report{Rows: 27, ErrorRows: 14, XRows: 13}, termsRow(Sellmeier2[float32]))
}

func TestSellmeierDerivativesReplays(t *testing.T) {
	row := func(a []float64, _ string) (out[float64], error) {
		y, e := SellmeierDerivatives(a[0], a[1], rowsOf[float64, [2]float64](a[2:]))
		return three(y), e
	}
	row32 := func(a []float32, _ string) (out[float32], error) {
		y, e := SellmeierDerivatives(a[0], a[1], rowsOf[float32, [2]float32](a[2:]))
		return three(y), e
	}
	replayFunction[float64](t, "sellmeier_derivatives", report{Rows: 43, ErrorRows: 17, XRows: 23}, row)
	replayFunction[float32](t, "sellmeier_derivatives", report{Rows: 43, ErrorRows: 21, XRows: 22}, row32)
}
