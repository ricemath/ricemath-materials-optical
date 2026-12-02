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
	replayFunction[float64](t, "evaluate", report{Rows: 18, ErrorRows: 6, XRows: 12}, evaluateRow[float64])
	replayFunction[float32](t, "evaluate", report{Rows: 18, ErrorRows: 6, XRows: 12}, evaluateRow[float32])
}

func dispatchProperties[T Float](t *testing.T) {
	for f := uint8(1); f <= 9; f++ {
		short := []T{0.25, 0.125}
		var padded [17]T
		copy(padded[:], short)
		for _, lambda := range []T{1.25, 1.5, 2} {
			a, e1 := Evaluate(f, short, lambda)
			b, e2 := Evaluate(f, padded[:], lambda)
			require(t, e1 == nil && e2 == nil && bits(a) == bits(b), f, lambda, a, b)
		}
	}
	terms := [][2]T{{0.5, 0.125}, {0.25, 0.25}}
	for _, lambda := range []T{0.75, 1.5, 3} {
		c := []T{0.25, 0.5, 0.125, 0.25, 0.25}
		withZero := []T{0.25, 0, lambda, 0.5, 0.125, 0.25, 0.25}
		n, e1 := Evaluate(1, c, lambda)
		z, e2 := Evaluate(1, withZero, lambda)
		s, e3 := Sellmeier(lambda, 0.25, terms)
		require(t, e1 == nil && e2 == nil && e3 == nil && bits(n) == bits(z) && bits(n) == bits(s), lambda, n, z, s)
	}
}

func TestEvaluateDispatchPropertiesBothPrecisions(t *testing.T) {
	dispatchProperties[float64](t)
	dispatchProperties[float32](t)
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
