package materialsoptical

import (
	"math"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-materials-optical-rust/go/internal/fixture"
)

func formsEvaluate[T Float](name string, a []T) (T, [3]T, error, error) {
	var n T
	var d [3]T
	var base, e error
	switch name {
	case "gas":
		n, base = Gas(a[0], a[1], rowsOf[T, [2]T](a[2:]))
		d, e = GasDerivatives(a[0], a[1], rowsOf[T, [2]T](a[2:]))
	case "retro":
		n, base = Retro(a[0], [4]T(a[1:]))
		d, e = RetroDerivatives(a[0], [4]T(a[1:]))
	default:
		n, base = Exotic(a[0], [6]T(a[1:]))
		d, e = ExoticDerivatives(a[0], [6]T(a[1:]))
	}
	return n, d, base, e
}

func replayForms[T Float](t *testing.T) {
	t.Helper()
	for _, name := range []string{"gas", "retro", "exotic"} {
		r := replay[T](t, name, func(a []T, _ string) (out[T], error) {
			n, d, base, e := formsEvaluate(name, a)
			require(t, (base == nil) == (e == nil) && math.Float64bits(float64(n)) == math.Float64bits(float64(d[0])), name, a)
			if base != nil {
				return one(n), base
			}
			return one(n), e
		})
		t.Logf("%s: %+v", name, r)
		require(t, r.Rows == map[string]int{"gas": 20, "retro": 18, "exotic": 18}[name], r)
	}
	table := must(fixture.Read("../tests/data/" + forType[T]("forms_derivatives_f32.tsv", "forms_derivatives.tsv")))
	s := replayState{last: make(map[string][2]float64)}
	require(t, len(table.Rows) == 24, len(table.Rows))
	for _, r := range table.Rows {
		n, d, base, e := formsEvaluate(strings.TrimSuffix(r[0], "_derivatives"), arguments[T](r[1]))
		if r[2] != "-" {
			require(t, errorMatches(r[2], e) && errorMatches(r[2], base), r, e)
			continue
		}
		require(t, e == nil && math.Float64bits(float64(n)) == math.Float64bits(float64(d[0])), r, e)
		floatChecks(r, d[:], &s)
	}
	t.Logf("derivatives: rows=%d worst=%g", len(table.Rows), s.Worst)
	require(t, len(s.failures) == 0, s.failures)
}

func TestGasRetroExoticDerivativesReplay(t *testing.T) {
	replayForms[float64](t)
	replayForms[float32](t)
}
