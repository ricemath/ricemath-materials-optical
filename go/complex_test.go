package materialsoptical

import (
	"math"
	"testing"
)

func TestComplexArithmetic(t *testing.T) {
	p, q := NewComplex(1.0, 2.0), NewComplex(3.0, -4.0)
	got := []Complex[float64]{p.add(q), p.sub(q), p.mul(q), p.neg(), p.Conj(), p.Scale(2)}
	want := []Complex[float64]{{4, -2}, {-2, 6}, {11, 2}, {-1, -2}, {1, -2}, {2, 4}}
	for i := range got {
		if got[i] != want[i] {
			t.Errorf("operation %d: %v", i, got[i])
		}
	}
	require(t, !(q.NormSqr() != 25 || q.Abs() != 5 || !p.IsFinite() || NewComplex(math.NaN(), 0.0).IsFinite() || NewComplex(0.0, math.Inf(1)).IsFinite() || math.Float32bits(ComplexReal(float32(2.5)).Im) != 0), "complex methods")
}

func TestComplexDivisionBothBranchesAndNoOverflow(t *testing.T) {
	p := NewComplex(11.0, 2.0)
	require(t, !(p.div(NewComplex(3.0, -4.0)) != NewComplex(1.0, 2.0) || p.div(NewComplex(-4.0, 2.0)) != NewComplex(-2.0, -1.5)), "division branches")
	big := NewComplex(1e200, 1e200)
	require(t, !(big.div(big) != ComplexReal(1.0)), "overflow")
	q := ComplexReal(float32(1)).div(NewComplex(float32(0), float32(2)))
	require(t, !(math.Float32bits(q.Re) != 0 || math.Float32bits(q.Im) != math.Float32bits(-0.5)), q)
}

func TestComplexFloatHelpers(t *testing.T) {
	require(t, !(powf(2.0, 10.0) != 1024 || ln(float32(1)) != 0 || atan2(1.0, 0.0) != math.Pi/2), "float wrappers")
	x := 1 + 0x1p-30
	y := float32(1 + 0x1p-12)
	require(t, !(fma(x, x, -1) != 0x1p-29+0x1p-60 || fma(y, y, -1) != float32(0x1p-11+0x1p-24)), "fused rounding")
}

func require(t *testing.T, ok bool, detail ...any) {
	t.Helper()
	if !ok {
		t.Fatal(detail...)
	}
}

func checkEach[V any](t *testing.T, values []V, check func(V) bool) {
	t.Helper()
	for _, v := range values {
		require(t, check(v), v)
	}
}
