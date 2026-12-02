package materialsoptical

import (
	"math"
	"slices"
	"testing"
)

func sellmeierRow[T Float](a []T, _ string) (out[T], error) {
	y, e := Sellmeier(a[0], a[1], rowsOf[T, [2]T](a[2:]))
	return one(y), e
}

func sellmeier2Row[T Float](a []T, _ string) (out[T], error) {
	y, e := Sellmeier2(a[0], a[1], rowsOf[T, [2]T](a[2:]))
	return one(y), e
}

func sellmeierDerivativeRow[T Float](a []T, _ string) (out[T], error) {
	y, e := SellmeierDerivatives(a[0], a[1], rowsOf[T, [2]T](a[2:]))
	return three(y), e
}

func TestSellmeierReplays(t *testing.T) {
	replayFunction[float64](t, "sellmeier", report{Rows: 43, ErrorRows: 17, XRows: 23}, sellmeierRow[float64])
	replayFunction[float32](t, "sellmeier", report{Rows: 43, ErrorRows: 21, XRows: 22}, sellmeierRow[float32])
}

func TestSellmeier2Replays(t *testing.T) {
	replayFunction[float64](t, "sellmeier2", report{Rows: 27, ErrorRows: 11, XRows: 14}, sellmeier2Row[float64])
	replayFunction[float32](t, "sellmeier2", report{Rows: 27, ErrorRows: 14, XRows: 13}, sellmeier2Row[float32])
}

func TestSellmeierDerivativesReplays(t *testing.T) {
	replayFunction[float64](t, "sellmeier_derivatives", report{Rows: 43, ErrorRows: 17, XRows: 23}, sellmeierDerivativeRow[float64])
	replayFunction[float32](t, "sellmeier_derivatives", report{Rows: 43, ErrorRows: 21, XRows: 22}, sellmeierDerivativeRow[float32])
}

var silica = [][2]float64{{0.6961663, 0.0684043}, {0.4079426, 0.1162414}, {0.8974794, 9.896161}}

func rel(a, b float64) float64 { return math.Abs(a-b) / math.Max(math.Abs(a), math.Abs(b)) }

func TestSellmeierModelsAgree(t *testing.T) {
	squared := make([][2]float64, len(silica))
	for i, r := range silica {
		squared[i] = [2]float64{r[0], r[1] * r[1]}
	}
	for _, lam := range []float64{0.3, 0.6328, 1.55, 3.0} {
		d, e := SellmeierDerivatives(lam, 0, silica)
		n, _ := Sellmeier(lam, 0, silica)
		n2, _ := Sellmeier2(lam, 0, squared)
		h := 1e-5 * lam
		up, _ := Sellmeier(lam+h, 0, silica)
		down, _ := Sellmeier(lam-h, 0, silica)
		require(t, e == nil && bits(d[0]) == bits(n), lam, d, n)
		require(t, rel(d[0], n2) <= 8*0x1p-52, lam, d[0], n2)
		require(t, rel(d[1], (up-down)/(2*h)) <= 1e-6, lam)
	}
}

func TestSellmeierDispersionIsNormalAndOrderFree(t *testing.T) {
	terms := make([][2]float32, len(silica))
	for i, r := range silica {
		terms[i] = [2]float32{float32(r[0]), float32(r[1])}
	}
	reversed := slices.Clone(terms)
	slices.Reverse(reversed)
	for _, lam := range []float32{0.25, 0.5, 1, 2, 5} {
		d, e := SellmeierDerivatives(lam, 0, terms)
		m, _ := Sellmeier(lam, 0, reversed)
		require(t, e == nil && d[1] < 0 && abs(d[0]-m) <= 8*epsilon[float32]()*d[0], lam, d, m)
	}
}

func TestSellmeierInputRulesInSignatureOrder(t *testing.T) {
	nan, inf := math.NaN(), math.Inf(1)
	_, e1 := Sellmeier(nan, nan, [][2]float64{{1, -1}})
	_, e2 := Sellmeier[float32](0, 0, nil)
	_, e3 := Sellmeier(1, inf, [][2]float64{{1, -1}})
	_, e4 := Sellmeier(1, 0, [][2]float64{{1, -1}})
	_, e5 := Sellmeier(1, 0, [][2]float64{{1, 0.1}, {nan, 0.1}})
	_, e6 := Sellmeier2(1, 0, [][2]float64{{1, -1}})
	_, e7 := Sellmeier2[float32](1, 0, [][2]float32{{1, float32(nan)}})
	_, e8 := SellmeierDerivatives[float64](-1, 0, nil)
	got := []string{errName(e1), errName(e2), errName(e3), errName(e4), errName(e5), errName(e6), errName(e7), errName(e8)}
	require(t, slices.Equal(got, []string{"lambda", "lambda", "a", "terms", "terms", "none", "terms", "lambda"}), got)
}

func TestSellmeierPolesAndBandsHaveNoValue(t *testing.T) {
	_, e1 := Sellmeier(0.5, 0, [][2]float64{{1, 0.5}})
	_, e2 := Sellmeier2(0.5, 0, [][2]float64{{1, 0.25}})
	_, e3 := Sellmeier(1.01, 0, [][2]float64{{-5, 1}}) // inside the band: n^2 < 0
	_, e4 := SellmeierDerivatives[float32](1, 0, [][2]float32{{1, 1}})
	_, e5 := Sellmeier[float64](1, -1, nil)
	for _, e := range []error{e1, e2, e3, e4, e5} {
		require(t, errName(e) == "NoValue", e)
	}
}

func TestSellmeierExactValues(t *testing.T) {
	n1, _ := Sellmeier[float64](0.6, 3, nil)
	n2, _ := Sellmeier[float32](0.6, 1, [][2]float32{{1, 0}})
	n3, _ := Sellmeier2(2, 0, [][2]float64{{3, 0}})
	d, e := SellmeierDerivatives(0.6, 2, [][2]float64{{1, 0}})
	require(t, bits(n1) == bits(2.0) && bits(n2) == bits(float32(math.Sqrt(3))) && bits(n3) == bits(2.0), n1, n2, n3)
	require(t, e == nil && bits(d[0]) == bits(2.0) && bits(d[1]) == 0 && bits(d[2]) == 0, d, e)
}
