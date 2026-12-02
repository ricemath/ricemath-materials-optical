package materialsoptical

import (
	"testing"
)

func termsRow[T Float](f func(T, T, [][2]T) (T, error)) func([]T, string) (out[T], error) {
	return func(a []T, _ string) (out[T], error) {
		y, e := f(a[0], a[1], rowsOf[T, [2]T](a[2:]))
		return one(y), e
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
