package materialsoptical

import (
	"math"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-materials-optical-rust/go/internal/fixture"
)

func formsModel[T Float](name string, a []T) (T, error) {
	switch name {
	case "gas":
		return Gas(a[0], a[1], rowsOf[T, [2]T](a[2:]))
	case "retro":
		return Retro(a[0], [4]T(a[1:]))
	default:
		return Exotic(a[0], [6]T(a[1:]))
	}
}

func formsDerivative[T Float](name string, a []T) ([3]T, error) {
	switch name {
	case "gas":
		return GasDerivatives(a[0], a[1], rowsOf[T, [2]T](a[2:]))
	case "retro":
		return RetroDerivatives(a[0], [4]T(a[1:]))
	default:
		return ExoticDerivatives(a[0], [6]T(a[1:]))
	}
}

func replayForms[T Float](t *testing.T) {
	t.Helper()
	for i, name := range []string{"gas", "retro", "exotic"} {
		for _, derivative := range []bool{false, true} {
			r := replay[T](t, name, func(a []T, _ string) (out[T], error) {
				if derivative {
					y, e := formsDerivative(name, a)
					return one(y[0]), e
				}
				y, e := formsModel(name, a)
				return one(y), e
			})
			want := []report{{20, 9, 11, 0}, {18, 8, 10, 0}, {18, 8, 10, 0}}[i]
			if is32[T]() && i == 2 {
				want = report{18, 7, 11, 0}
			}
			t.Logf("%s derivative=%v: %+v", name, derivative, r)
			require(t, r.Rows == want.Rows && r.ErrorRows == want.ErrorRows && r.XRows == want.XRows, r)
		}
	}
	table := must(fixture.Read("../tests/data/" + forType[T]("forms_derivatives_f32.tsv", "forms_derivatives.tsv")))
	s := replayState{last: make(map[string][2]float64)}
	counts := map[string][3]int{}
	for _, r := range table.Rows {
		name := strings.TrimSuffix(r[0], "_derivatives")
		a, c := arguments[T](r[1]), counts[name]
		y, e := formsDerivative(name, a)
		c[0]++
		if r[2] != "-" {
			c[1]++
			require(t, errorMatches(r[2], e), r, e)
		} else {
			require(t, e == nil, r, e)
			require(t, math.Float64bits(float64(y[0])) == math.Float64bits(float64(must(formsModel(name, a)))), r)
			floatChecks(r, y[:], &s)
			if r[6] != "-" {
				c[2]++
			}
		}
		counts[name] = c
	}
	require(t, len(s.failures) == 0, s.failures)
	for _, name := range []string{"gas", "retro", "exotic"} {
		t.Logf("%s derivatives: counts=%v worst=%g", name, counts[name], s.Worst)
		require(t, counts[name] == [3]int{8, 3, 5}, counts)
	}
	huge := fromF64[T](forType[T](math.MaxFloat32, math.MaxFloat64)) * T(0.75)
	_, e := GasDerivatives(T(1), T(0), [][2]T{{-huge, 0}})
	require(t, errorMatches("NoValue", e), e)
	_, e = ExoticDerivatives(T(1), [6]T{1, 0, 0, huge, 1, 1})
	require(t, errorMatches("NoValue", e), e)
}

func TestGasRetroExoticDerivativesReplay(t *testing.T) {
	replayForms[float64](t)
	replayForms[float32](t)
}

func formsConstants[T Float](t *testing.T) {
	t.Helper()
	for _, l := range []T{0.25, 0.5, 2, 8} {
		for _, a := range []T{-0.5, 0, 0.25, 2} {
			require(t, must(Gas(l, a, nil)) == 1+a, l, a)
		}
		require(t, must(Retro(l, [4]T{})) == 1, l)
		for _, r := range []T{-0.25, 0, 0.25, 0.75} {
			n := must(Retro(l, [4]T{r}))
			expected := math.Sqrt((1 + 2*float64(r)) / (1 - float64(r)))
			require(t, math.Abs(float64(n)-expected) <= 4*float64(epsilon[T]())*expected, l, r)
		}
		for _, c := range []T{0.25, 1, 2, 9} {
			n := must(Exotic(l, [6]T{c, 0, 0, 0, 0, 1}))
			expected := math.Sqrt(float64(c))
			require(t, math.Abs(float64(n)-expected) <= 4*float64(epsilon[T]())*expected, l, c)
		}
		_, e := Retro(l, [4]T{1})
		require(t, errorMatches("NoValue", e), e)
	}
}

func TestGasRetroExoticConstantModelProperties(t *testing.T) {
	formsConstants[float64](t)
	formsConstants[float32](t)
}

func TestGasRetroExoticInputChecksPrecedePoles(t *testing.T) {
	nan := math.NaN()
	for _, c := range []struct {
		name string
		a    []float64
		want string
	}{
		{"gas", []float64{nan, nan, nan, 1}, "InvalidInput:lambda"},
		{"gas", []float64{1, nan, nan, 1}, "InvalidInput:a"},
		{"gas", []float64{1, 0, 1, 1, nan, 0}, "InvalidInput:terms"},
		{"retro", []float64{nan, nan, nan, nan, nan}, "InvalidInput:lambda"},
		{"retro", []float64{1, 0, 1, 1, nan}, "InvalidInput:c"},
		{"exotic", []float64{nan, nan, nan, nan, nan, nan, nan}, "InvalidInput:lambda"},
		{"exotic", []float64{1, 1, 1, 1, 0, 0, nan}, "InvalidInput:c"},
		{"gas", []float64{1, 0, 0, 1}, "NoValue"},
		{"retro", []float64{1, 0, 0, 1, 0}, "NoValue"},
		{"exotic", []float64{1, 1, 0, 1, 0, 0, 1}, "NoValue"},
		{"exotic", []float64{1, 1, 0, 0, 0, 1, 0}, "NoValue"},
	} {
		_, e := formsModel(c.name, c.a)
		require(t, errorMatches(c.want, e), c, e)
		_, e = formsDerivative(c.name, c.a)
		require(t, errorMatches(c.want, e), c, e)
	}
}

func TestGasRetroExoticDerivativesFiniteDifferences(t *testing.T) {
	for i, name := range []string{"gas", "retro", "exotic"} {
		rest := [][]float64{{0.1, 0.01, 100, -0.002, 50}, {0.1, 0.01, 0.01, 0.0001}, {2.25, 0.001, 0.01, 0.002, 0.1, 0.02}}[i]
		for _, l := range []float64{0.2, 0.7, 2, 20} {
			a, h := append([]float64{l}, rest...), l*1e-4
			y := must(formsDerivative(name, a))
			a[0] = l + h
			plus := must(formsModel(name, a))
			a[0] = l - h
			minus := must(formsModel(name, a))
			require(t, math.Abs((plus-minus)/(2*h)-y[1]) <= 1e-6*math.Abs(y[1])+1e-11, name, l, y)
			require(t, math.Abs((plus-2*y[0]+minus)/(h*h)-y[2]) <= 1e-4*math.Abs(y[2])+1e-6, name, l, y)
		}
	}
}
