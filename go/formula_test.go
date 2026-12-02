package materialsoptical

import (
	"math"
	"slices"
	"testing"
)

func evaluateRow[T Float](a []T, s string) (out[T], error) {
	y, e := Evaluate(uint8(index(s)&0xff), a[2:], a[1])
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
	for _, c := range [][]float64{{nan}, {0, 1, -1}, {0, 1, 1}} {
		got, e1 := Evaluate(1, c, 1)
		var terms [][2]float64
		if len(c) > 2 {
			terms = [][2]float64{{c[1], c[2]}}
		}
		want, e2 := Sellmeier(1, c[0], terms)
		require(t, errName(e1) == errName(e2) && bits(got) == bits(want), c, e1, e2)
	}
}

func TestEvaluateNonfiniteTermWeights(t *testing.T) {
	for _, f := range []uint8{1, 2, 3, 5, 6} {
		for _, weight := range []float64{math.NaN(), math.Inf(1), math.Inf(-1)} {
			_, e := Evaluate(f, []float64{1, weight, 0}, 1)
			require(t, errName(e) == "terms", f, weight, e)
			_, e = Evaluate(f, []float32{1, float32(weight), 0}, 1)
			require(t, errName(e) == "terms", f, weight, e)
		}
	}
}
