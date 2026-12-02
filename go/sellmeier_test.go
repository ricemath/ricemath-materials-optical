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

