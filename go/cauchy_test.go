package materialsoptical

import (
	"math"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-materials-optical-rust/go/internal/fixture"
)

func cauchyModel[T Float](name string, a []T) (T, error) {
	switch name {
	case "cauchy":
		return Cauchy(a[0], a[1], rowsOf[T, [2]T](a[2:]))
	case "conrady":
		return Conrady(a[0], a[1], a[2], a[3])
	default:
		return Herzberger(a[0], [6]T(a[1:]))
	}
}

func derivativeModel[T Float](name string, a []T) ([3]T, error) {
	switch name {
	case "cauchy":
		return CauchyDerivatives(a[0], a[1], rowsOf[T, [2]T](a[2:]))
	case "conrady":
		return ConradyDerivatives(a[0], a[1], a[2], a[3])
	default:
		return HerzbergerDerivatives(a[0], [6]T(a[1:]))
	}
}

func replayCauchy[T Float](t *testing.T) {
	t.Helper()
	for i, name := range []string{"cauchy", "conrady", "herzberger"} {
		for _, derivative := range []bool{false, true} {
			r := replay[T](t, name, func(a []T, _ string) (out[T], error) {
				if derivative {
					y, e := derivativeModel(name, a)
					return one(y[0]), e
				}
				y, e := cauchyModel(name, a)
				return one(y), e
			})
			t.Logf("%s derivative=%v: %+v", name, derivative, r)
			want := []report{{20, 10, 10, 0}, {20, 10, 10, 0}, {21, 11, 10, 0}}[i]
			require(t, r.Rows == want.Rows && r.ErrorRows == want.ErrorRows && r.XRows == want.XRows, r)
		}
	}
	table := must(fixture.Read("../tests/data/" + forType[T]("cauchy_derivatives_f32.tsv", "cauchy_derivatives.tsv")))
	require(t, strings.Join(table.Columns, "\t") == "function\targs\terror\to\tscale\tk\tx\tmono\tgroup", table.Columns)
	counts := map[string][3]int{}
	s := replayState{last: make(map[string][2]float64)}
	for _, r := range table.Rows {
		name := strings.TrimSuffix(r[0], "_derivatives")
		a := arguments[T](r[1])
		y, err := derivativeModel(name, a)
		c := counts[name]
		c[0]++
		if r[2] != "-" {
			c[1]++
			require(t, errorMatches(r[2], err), r, err)
		} else {
			require(t, err == nil, r, err)
			require(t, math.Float64bits(float64(y[0])) == math.Float64bits(float64(must(cauchyModel(name, a)))), r)
			floatChecks(r, y[:], &s)
			if r[6] != "-" {
				c[2]++
			}
			require(t, r[7] != "down" || y[1] < 0, r)
		}
		counts[name] = c
	}
	require(t, len(s.failures) == 0, s.failures)
	for i, name := range []string{"cauchy", "conrady", "herzberger"} {
		want := [][3]int{{31, 16, 15}, {23, 11, 12}, {30, 17, 13}}[i]
		if is32[T]() && i == 0 {
			want = [3]int{31, 17, 14}
		}
		t.Logf("%s derivatives: counts=%v worst=%g", name, counts[name], s.Worst)
		require(t, counts[name] == want, counts)
	}
	tiny := fromF64[T](forType[T](0x1p-126, 0x1p-1022))
	require(t, must(CauchyDerivatives(tiny, T(1.5), [][2]T{{0.25, 0}, {0.5, 1}})) == [3]T{1.75, 0.5, 0}, "constant and linear powers")
}

func TestCauchyDerivativesFixtureRoutes(t *testing.T) {
	replayCauchy[float64](t)
	replayCauchy[float32](t)
}

func cauchyProperties[T Float](t *testing.T) {
	t.Helper()
	previous := [3]T{T(math.MaxFloat32), T(math.MaxFloat32), T(math.MaxFloat32)}
	for _, l := range []T{0.001, 0.4, 0.5, 0.6, 0.8, 1, 7} {
		require(t, must(Cauchy(l, T(1.5), [][2]T{{0.25, 0}})) == T(1.75), l)
		require(t, must(Conrady(l, T(1.5), 0, 0)) == T(1.5), l)
		require(t, must(Herzberger(l, [6]T{1.5})) == T(1.5), l)
		for i, a := range [][]T{{l, 1.5, 0.004, -2, 0.0001, -4}, {l, 1.5, 0.01, 0.001}, {l, 1.4, 0.01, 0.0001, -0.001, 0, 0}} {
			n := must(cauchyModel([]string{"cauchy", "conrady", "herzberger"}[i], a))
			require(t, n < previous[i], n, previous)
			previous[i] = n
		}
	}
	for _, n := range []T{0, -1, fromF64[T](math.Inf(1)), fromF64[T](math.NaN())} {
		_, e := positiveIndex(n)
		require(t, errorMatches("NoValue", e), n, e)
	}
	require(t, must(positiveIndex(T(1.5))) == T(1.5), "positive index")
}

func TestCauchyConstantsAndIndexRules(t *testing.T) {
	cauchyProperties[float64](t)
	cauchyProperties[float32](t)
}

func TestCauchyInputRulesInSignatureOrder(t *testing.T) {
	nan := math.NaN()
	for _, c := range []struct {
		name string
		a    []float64
		want string
	}{
		{"cauchy", []float64{0, nan, nan, 0}, "lambda"},
		{"cauchy", []float64{1, nan, nan, 0}, "a"},
		{"cauchy", []float64{1, 1.5, 0, nan}, "terms"},
		{"conrady", []float64{-1, nan, nan, nan}, "lambda"},
		{"conrady", []float64{1, nan, nan, nan}, "a"},
		{"conrady", []float64{1, 1.5, nan, nan}, "b"},
		{"conrady", []float64{1, 1.5, 0, nan}, "c"},
		{"herzberger", []float64{nan, nan, nan, nan, nan, nan, nan}, "lambda"},
		{"herzberger", []float64{1, 1.5, 0, 0, 0, 0, nan}, "c"},
	} {
		_, e := cauchyModel(c.name, c.a)
		require(t, errorMatches("InvalidInput:"+c.want, e), c, e)
	}
	for _, c := range []struct {
		name string
		a    []float64
	}{{"cauchy", []float64{1, 0}}, {"cauchy", []float64{0.001, 1.5, 1, -400}}, {"conrady", []float64{1, -1.5, 0, 0}}, {"herzberger", []float64{1, 0, 0, 0, 0, 0, 0}}} {
		_, e := cauchyModel(c.name, c.a)
		require(t, errorMatches("NoValue", e), c, e)
	}
}

func TestHerzbergerPoleHasNoValue(t *testing.T) {
	// Read pole cases from generated rows rather than copying fixture numbers.
	for _, r := range rows[float64]() {
		if r[0] == "herzberger" && r[2] == "NoValue" {
			_, e := cauchyModel("herzberger", arguments[float64](r[1]))
			require(t, errorMatches("NoValue", e), r, e)
		}
	}
}

func TestCauchyDerivativesFiniteDifferences(t *testing.T) {
	for i, name := range []string{"cauchy", "conrady", "herzberger"} {
		rest := [][]float64{{1.5, 0.004, -2, 0.0001, -4}, {1.5, 0.01, 0.001}, {1.5, 0.01, 0.0001, -0.001, 0.00001, -0.000001}}[i]
		for _, l := range []float64{0.4, 0.7, 1.2, 2} {
			a := append([]float64{l}, rest...)
			y := must(derivativeModel(name, a))
			h := l * 1e-4
			a[0] = l + h
			plus := must(cauchyModel(name, a))
			a[0] = l - h
			minus := must(cauchyModel(name, a))
			require(t, math.Abs((plus-minus)/(2*h)-y[1]) <= 1e-5*math.Abs(y[1]), name, l, y)
			require(t, math.Abs((plus-2*y[0]+minus)/(h*h)-y[2]) <= 1e-4*math.Abs(y[2]), name, l, y)
		}
	}
}
