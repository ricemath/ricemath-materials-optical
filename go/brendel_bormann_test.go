package materialsoptical

import (
	"errors"
	"math"
	"testing"
)

func bbModel[T Float](a []T, _ string) (out[T], error) {
	flat := a[4:]
	if len(a) == 9 {
		invariant(isFinite(a[4]))
		flat = a[5:]
	}
	z, err := BrendelBormann(a[0], a[1], a[2], a[3], rowsOf[T, [4]T](flat))
	return pair(z), err
}

func replayBB[T Float](t *testing.T) {
	t.Helper()
	r := replay[T](t, "brendel_bormann", bbModel[T])
	t.Logf("replay: %+v", r)
	require(t, r.Rows == 28 && r.ErrorRows == 16 && r.XRows == 12, r)
}
func TestBrendelBormannReplayF64(t *testing.T) { replayBB[float64](t) }
func TestBrendelBormannReplayF32(t *testing.T) { replayBB[float32](t) }
func TestBrendelBormannInvalidRowLayoutPreservesOscillatorFields(t *testing.T) {
	for _, bad := range [][4]float64{{0.5, 2, 0.1, 0}, {0.5, -2, 0.1, 0.3}, {math.NaN(), 2, 0.1, 0.3}, {0.5, 2, -0.1, 0.3}} {
		a := append([]float64{1, 2, 0, 0, 0.5}, bad[:]...)
		_, err := bbModel(a, "")
		var invalid *InvalidInputError
		require(t, errors.As(err, &invalid) && invalid.Name == "oscillators", err)
	}
	got := must(bbModel([]float64{1, 2, 0, 0, 0.5, 0.7, 2, 0.1, 0.3}, ""))
	require(t, got.Values[0] == must(BrendelBormann(1.0, 2, 0, 0, [][4]float64{{0.7, 2, 0.1, 0.3}})).Re && got.Values[1] == must(BrendelBormann(1.0, 2, 0, 0, [][4]float64{{0.7, 2, 0.1, 0.3}})).Im, got)
}

func passiveBB[T Float](t *testing.T) {
	t.Helper()
	checkEach(t, rows[T](), func(r []string) bool {
		return r[0] != "brendel_bormann" || r[2] != "-" || must(bbModel(arguments[T](r[1]), "")).Values[1] >= 0
	})
}

func TestBrendelBormannValueRowsArePassive(t *testing.T) {
	passiveBB[float64](t)
	passiveBB[float32](t)
}

func drudeBB[T Float](t *testing.T) {
	t.Helper()
	for _, w := range []float64{0.3, 1, 3, 8} {
		for _, g := range []float64{0, 0.1, 2} {
			omega, gamma, wp, f := fromF64[T](w), fromF64[T](g), fromF64[T](2.5), fromF64[T](0.7)
			term := ComplexReal(f * wp * wp).div(NewComplex(omega*omega, omega*gamma))
			want := ComplexReal(T(1)).sub(term)
			got, e := BrendelBormann(omega, wp, f, gamma, nil)
			require(t, (e == nil && got.sub(want).Abs() <= 8*epsilon[T]()*(1+term.Abs())), got, e)
		}
	}
}

func TestBrendelBormannNoOscillatorsEqualsDrude(t *testing.T) {
	drudeBB[float64](t)
	drudeBB[float32](t)
}

func TestBrendelBormannNarrowGaussianEqualsLorentz(t *testing.T) {
	checkEach(t, []float64{0.3, 1, 2, 3, 8}, func(omega float64) bool {
		term := ComplexReal(0.7 * 2.5 * 2.5).div(NewComplex((2-omega)*(2+omega), -omega*0.1))
		return must(BrendelBormann(omega, 2.5, 0, 0, [][4]float64{{0.7, 2, 0.1, 1e-6}})).sub(ComplexReal(1.0)).sub(term).Abs() <= 1e-6*term.Abs()
	})
}

func TestBrendelBormannValidationPrecedesComputation(t *testing.T) {
	for _, bad := range []float64{math.NaN(), math.Inf(1), -1} {
		_, e := BrendelBormann(0.0, bad, bad, bad, [][4]float64{{bad, bad, bad, bad}})
		var invalid *InvalidInputError
		require(t, errors.As(e, &invalid) && invalid.Name == "omega", e)
	}
	for _, bad := range [][4]float64{{0, 1, 0.1, 0}, {0, -1, 0.1, 0.2}, {math.NaN(), 1, 0.1, 0.2}, {0, 1, -0.1, 0.2}} {
		_, e := BrendelBormann(1.0, 0, 0, 0, [][4]float64{bad})
		var invalid *InvalidInputError
		require(t, errors.As(e, &invalid) && invalid.Name == "oscillators", e)
	}
	_, e := BrendelBormann(1.0, math.MaxFloat64, 1, 0, nil)
	require(t, errors.Is(e, ErrNoValue), e)
	z, e := BrendelBormann(1.0, 1, 0, 0, [][4]float64{{0, 1, 0, 0.1}})
	require(t, !(e != nil || math.Float64bits(z.Re) != math.Float64bits(1) || math.Float64bits(z.Im) != 0), z, e)
}

func TestBrendelBormannOriginIsExact(t *testing.T) {
	a, b := faddeeva(ComplexReal(0.0)), faddeeva(ComplexReal(float32(0)))
	require(t, math.Float64bits(a.Re) == math.Float64bits(1) && math.Float64bits(a.Im) == 0 && math.Float32bits(b.Re) == math.Float32bits(1) && math.Float32bits(b.Im) == 0, a, b)
}

func TestBrendelBormannDifferentialIdentity(t *testing.T) {
	checkEach(t, [][2]float64{{0, 0.1}, {1, 0.5}, {-3, 0.01}, {6, 2}, {11.99, 0.1}, {12.01, 0.1}, {30, 4}}, func(v [2]float64) bool {
		z, h := NewComplex(v[0], v[1]), ComplexReal(1e-5)
		numerical := faddeeva(z.add(h)).sub(faddeeva(z.sub(h))).Scale(0.5 / h.Re)
		exact := z.mul(faddeeva(z)).Scale(-2).add(NewComplex(0.0, 2/math.Sqrt(math.Pi)))
		return numerical.sub(exact).Abs() <= 1e-6*exact.Abs()
	})
}

func TestBrendelBormannRealAxisAndReflection(t *testing.T) {
	checkEach(t, []float64{0.1, 1, 3, 6}, func(x float64) bool {
		return math.Abs(faddeeva(ComplexReal(x)).Re-math.Exp(-x*x)) <= 2e-15 && faddeeva(NewComplex(-x, 0.3)).sub(faddeeva(NewComplex(x, 0.3)).Conj()).Abs() <= 2e-15
	})
}
