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

func dispatchProperties[T Float](t *testing.T) {
	short := vals[T](0.25, 0.125)
	padded := append(slices.Clone(short), make([]T, 15)...)
	for formula := uint8(1); formula <= 9; formula++ {
		for _, l := range vals[T](1.25, 1.5, 2) {
			a, e1 := Evaluate(formula, short, l)
			b, e2 := Evaluate(formula, padded, l)
			require(t, e1 == nil && e2 == nil && bits(a) == bits(b), formula, l, e1, e2)
		}
	}
	a, terms := T(0.25), [][2]T{{0.5, 0.125}, {0.25, 0.25}}
	for _, l := range vals[T](0.75, 1.5, 3) {
		n, e1 := Evaluate(1, []T{a, 0.5, 0.125, 0.25, 0.25}, l)
		z, e2 := Evaluate(1, []T{a, 0, l, 0.5, 0.125, 0.25, 0.25}, l)
		s, e3 := Sellmeier(l, a, terms)
		require(t, e1 == nil && e2 == nil && e3 == nil && bits(n) == bits(z) && bits(n) == bits(s), l, n, z, s)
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
