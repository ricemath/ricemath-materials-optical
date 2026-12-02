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
	nan := math.NaN()
	_, e1 := Sellmeier(nan, nan, [][2]float64{{1, -1}})
	_, e2 := Sellmeier(1, nan, [][2]float64{{1, -1}})
	_, e3 := Sellmeier(1, 0, [][2]float64{{1, -1}})
	_, e4 := Sellmeier2(1, 0, [][2]float64{{1, -1}})
	got := []string{errName(e1), errName(e2), errName(e3), errName(e4)}
	require(t, slices.Equal(got, []string{"lambda", "a", "terms", "none"}), got)
}

