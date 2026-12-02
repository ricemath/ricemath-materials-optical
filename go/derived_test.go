package materialsoptical

import (
	"math"
	"testing"
)

func replayDerived[T Float](t *testing.T) {
	t.Helper()
	functions := []func([]T) (T, error){
		func(a []T) (T, error) { return GroupIndex(a[0], a[1], a[2]) },
		func(a []T) (T, error) { return GroupVelocityDispersion(a[0], a[1]) },
		func(a []T) (T, error) { return DispersionParameter(a[0], a[1]) },
		func(a []T) (T, error) { return AbbeNumber(a[0], a[1], a[2]) },
	}
	for i, name := range []string{"group_index", "group_velocity_dispersion", "dispersion_parameter", "abbe_number"} {
		r := replay[T](t, name, func(a []T, _ string) (out[T], error) {
			y, e := functions[i](a)
			return one(y), e
		})
		want := []report{{15, 10, 5, 0}, {11, 6, 5, 0}, {11, 6, 5, 0}, {18, 13, 5, 0}}[i]
		if is32[T]() && i == 3 {
			want = report{18, 14, 4, 0}
		}
		t.Logf("%s: %+v", name, r)
		require(t, r.Rows == want.Rows && r.ErrorRows == want.ErrorRows && r.XRows == want.XRows, r)
	}
	for _, n := range []T{1, 1.444, 3.5} {
		require(t, must(GroupIndex(T(1.55), n, 0)) == n, n)
	}
	_, e := AbbeNumber(T(1.5), T(1.6), T(1.6))
	require(t, errorMatches("NoValue", e), e)
}

func TestGroupIndexGroupVelocityDispersionDispersionParameterAbbeNumberReplays(t *testing.T) {
	replayDerived[float64](t)
	replayDerived[float32](t)
}

func TestDispersionParameterFollowsFromBeta2(t *testing.T) {
	for _, a := range [][2]float64{{1.55, -0.00418}, {0.8, 0.04}, {2, -1}} {
		beta := must(GroupVelocityDispersion(a[0], a[1]))
		want := -(2 * math.Pi * 299.792458 / (a[0] * a[0])) * beta * 1e-3
		require(t, math.Abs(must(DispersionParameter(a[0], a[1]))-want) <= 4*epsilon[float64]()*math.Abs(want), a)
	}
}

func TestDispersionParameterSilicaChangesSign(t *testing.T) {
	// Independent differentiation of the three silica Sellmeier terms from the Rust test.
	for _, l := range []float64{0.8, 1.55} {
		sum, d1, d2 := 1.0, 0.0, 0.0
		for _, r := range [][2]float64{{0.6961663, 0.0684043}, {0.4079426, 0.1162414}, {0.8974794, 9.896161}} {
			c2, l2 := r[1]*r[1], l*l
			d := l2 - c2
			sum += r[0] * l2 / d
			d1 += -2 * r[0] * l * c2 / (d * d)
			d2 += 2 * r[0] * c2 * (3*l2 + c2) / (d * d * d)
		}
		n := math.Sqrt(sum)
		dispersion := must(DispersionParameter(l, d2/(2*n)-d1*d1/(4*n*n*n)))
		require(t, (l == 1.55 && dispersion > 0) || (l == 0.8 && dispersion < 0), l, dispersion)
	}
}
