package materialsoptical

import (
	"math"
	"testing"
)

func replayDerived[T Float](t *testing.T) {
	t.Helper()
	for i, name := range []string{"group_index", "group_velocity_dispersion", "dispersion_parameter", "abbe_number"} {
		r := replay[T](t, name, func(a []T, _ string) (out[T], error) {
			var y T
			var e error
			switch i {
			case 0:
				y, e = GroupIndex(a[0], a[1], a[2])
			case 1:
				y, e = GroupVelocityDispersion(a[0], a[1])
			case 2:
				y, e = DispersionParameter(a[0], a[1])
			default:
				y, e = AbbeNumber(a[0], a[1], a[2])
			}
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
	// Use generated silica Sellmeier derivatives; that Go model belongs to a later row.
	found := 0
	for _, r := range rows[float64]() {
		if r[0] != "sellmeier_derivatives" || r[2] != "-" {
			continue
		}
		a := arguments[float64](r[1])
		if len(a) != 7 || a[1] != 0.6961663 || (a[0] != 0.8 && a[0] != 1.55) {
			continue
		}
		d := must(DispersionParameter(a[0], numbers(r[3])[2]))
		require(t, (a[0] == 1.55 && d > 0) || (a[0] == 0.8 && d < 0), r, d)
		found++
	}
	require(t, found == 2, found)
}
