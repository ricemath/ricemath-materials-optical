package materialsoptical

import (
	"math"
	"slices"
	"testing"
)

func evaluateRow[T Float](a []T, s string) (out[T], error) {
	y, e := Evaluate(uint8(index(s)), a[2:], a[1])
	return one(y), e
}

func TestEvaluateReplays(t *testing.T) {
	replayFunction[float64](t, "evaluate", report{Rows: 24, ErrorRows: 6, XRows: 12}, evaluateRow[float64])
	replayFunction[float32](t, "evaluate", report{Rows: 24, ErrorRows: 6, XRows: 12}, evaluateRow[float32])
}

func TestEvaluateValidationOrderAndModelErrors(t *testing.T) {
	nan := math.NaN()
	filled := slices.Repeat([]float64{nan}, 18)
	for _, f := range []uint8{0, 10, math.MaxUint8} {
		_, e := Evaluate(f, filled, nan)
		require(t, errName(e) == "formula", f, e)
	}
	_, e := Evaluate(1, make([]float64, 18), nan)
	require(t, errName(e) == "coefficients", e)
	cases := []struct {
		c      []float64
		lambda float64
		terms  [][2]float64
		a      float64
	}{
		{[]float64{nan}, nan, nil, nan},
		{[]float64{nan}, 1, nil, nan},
		{[]float64{0, 1, -1}, 1, [][2]float64{{1, -1}}, 0},
		{[]float64{0, 1, 1}, 1, [][2]float64{{1, 1}}, 0},
	}
	for _, c := range cases {
		got, e1 := Evaluate(1, c.c, c.lambda)
		want, e2 := Sellmeier(c.lambda, c.a, c.terms)
		require(t, errName(e1) == errName(e2) && bits(got) == bits(want), c, e1, e2)
	}
}
