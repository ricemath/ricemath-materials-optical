package materialsoptical_test

import (
	"errors"
	"math"
	"strings"
	"testing"

	materialsoptical "ricemath.com/materials-optical"
)

var names3 = []string{"a", "b", "c"}

func nearly(a, b float64) bool { return math.Abs(a-b) <= 1e-12*math.Max(1, math.Abs(b)) }

// Scenario: Correlated and independent propagation.
func TestUncertainCorrelated(t *testing.T) {
	g := []float64{2, -3, 0.5}
	u := []float64{0.1, 0.2, 0.4}
	r := [][]float64{{1, 0.5, -0.25}, {0.5, 1, 0.3}, {-0.25, 0.3, 1}}
	id := [][]float64{{1, 0, 0}, {0, 1, 0}, {0, 0, 1}}
	sum := func(r [][]float64) float64 {
		s := 0.0
		for i := range g {
			for j := range g {
				rij := 0.0
				if r == nil {
					if i == j {
						rij = 1
					}
				} else {
					rij = r[i][j]
				}
				s += g[i] * g[j] * u[i] * u[j] * rij
			}
		}
		return math.Sqrt(s)
	}
	for _, r := range [][][]float64{nil, id, r} {
		p, err := materialsoptical.Propagate(1, g, u, names3, r, nil)
		if err != nil || !nearly(p.Output.StdDev, sum(r)) {
			t.Fatal(r, p, err, sum(r))
		}
	}
	// An exact input contributes zero, even with an infinite partial.
	p, err := materialsoptical.Propagate(1, []float64{2, math.Inf(1), 0.5}, []float64{0.1, 0, 0.4}, names3, nil, nil)
	if err != nil || !nearly(p.Output.StdDev, math.Hypot(0.2, 0.2)) {
		t.Fatal(p, err)
	}
	bad := [][]float64{{1, 0.9, 0}, {0.8, 1, 0}, {0, 0, 1}}
	_, err = materialsoptical.Propagate(1, g, u, names3, bad, nil)
	var bc *materialsoptical.BadCorrelationError
	if !errors.As(err, &bc) {
		t.Fatal(err)
	}
	ind := [][]float64{{1, 2, 0}, {2, 1, 0}, {0, 0, 1}}
	if _, err = materialsoptical.Propagate(1, g, u, names3, ind, nil); !errors.As(err, &bc) {
		t.Fatal(err)
	}
}

func TestUncertainOverflowNeverBecomesZero(t *testing.T) {
	independent, err := materialsoptical.Propagate(1, []float64{1e200, 1}, []float64{0, 1}, names3[:2], nil, nil)
	if err != nil || independent.Output.StdDev != 1 {
		t.Fatal(independent, err)
	}

	corr := [][]float64{{1, -0.5}, {-0.5, 1}}
	correlated, err := materialsoptical.Propagate(1, []float64{1e200, 1e200}, []float64{1, 1}, names3[:2], corr, nil)
	if err != nil || !nearly(correlated.Output.StdDev, 1e200) {
		t.Fatal(correlated, err)
	}

	ordinary, err := materialsoptical.Propagate(1, []float64{2, 3}, []float64{0.1, 0.2}, names3[:2], nil, nil)
	if err != nil || !nearly(ordinary.Output.StdDev, math.Sqrt(0.4)) {
		t.Fatal(ordinary, err)
	}
}

// Scenario: Exact inputs.
func TestUncertainExact(t *testing.T) {
	m := materialsoptical.Exact(3)
	p, err := materialsoptical.Propagate(m.Value, []float64{1, 0, 2}, []float64{0, 0, 0}, names3, nil, nil)
	if err != nil || p.Output.StdDev != 0 || math.IsNaN(p.Output.StdDev) {
		t.Fatal(p, err)
	}
	p, err = materialsoptical.Propagate(1, []float64{math.Inf(1), math.NaN(), 2}, []float64{0, 0, 0}, names3, nil, nil)
	if err != nil || p.Output.StdDev != 0 {
		t.Fatal(p, err)
	}
}

// Scenario: Invalid standard deviations.
func TestUncertainInvalidStdDev(t *testing.T) {
	for _, s := range []float64{-1, math.Inf(1), math.Inf(-1), math.NaN()} {
		_, err := materialsoptical.NewMeasured(1, s)
		var e *materialsoptical.BadStdDevError
		if !errors.As(err, &e) || !strings.Contains(err.Error(), "std_dev") {
			t.Fatal(s, err)
		}
		_, err = materialsoptical.Propagate(1, []float64{1}, []float64{s}, []string{"x"}, nil, nil)
		if !errors.As(err, &e) || e.Input != "x" || !strings.Contains(err.Error(), "std_dev") {
			t.Fatal(s, err)
		}
	}
	if m, err := materialsoptical.NewMeasured(1, 0.5); err != nil || m.StdDev != 0.5 {
		t.Fatal(m, err)
	}
}

// Scenario: Range warning.
func TestUncertainRangeWarning(t *testing.T) {
	w := materialsoptical.RangeWarning([]float64{0.5, 0.3}, []float64{0.01, 0.2}, []float64{0, 0}, []float64{1, 10}, []string{"p", "lambda"})
	if w == nil || w.Input != "lambda" || w.Kind != "near_limit" {
		t.Fatal(w)
	}
	p, err := materialsoptical.Propagate(2, []float64{1, 1}, []float64{0.01, 0.2}, []string{"p", "lambda"}, nil, w)
	if err != nil || p.Output.Warning == nil || p.Output.StdDev == 0 {
		t.Fatal(p, err)
	}
	s := p.Output.String()
	if !strings.Contains(s, "near_limit") || !strings.Contains(s, w.Input) {
		t.Fatal(s)
	}
	if materialsoptical.RangeWarning([]float64{5}, []float64{1}, []float64{0}, []float64{10}, []string{"x"}) != nil {
		t.Fatal("no warning expected")
	}
	if w := materialsoptical.Limits([]float64{1}, []float64{0.5}, []string{"x"}, []bool{true}); w == nil || w.String() != "near_limit: x" {
		t.Fatal(w)
	}
}

// Scenario: Corner propagation.
func TestUncertainCorner(t *testing.T) {
	u := []float64{0.1, 0.1}
	names := []string{"a", "b"}
	r := [][]float64{{1, 0.5}, {0.5, 1}}
	grads := [][]float64{{1, 1}, {1, -1}, {3, 1}, {0, 0.1}}
	p0, err := materialsoptical.Propagate(0, grads[2], u, names, r, nil)
	if err != nil {
		t.Fatal(err)
	}
	top := p0.Output.StdDev
	for _, step := range []float64{0, 0.01 * top, 0.005 * top} {
		p, err := materialsoptical.Corner(materialsoptical.SeamOutput{Value: 2, Gradients: grads, Step: step, Reason: "seam"}, u, names, r)
		if err != nil || p.Output.Warning == nil || p.Output.Warning.Kind != "near_limit" {
			t.Fatal(step, p, err)
		}
		if !nearly(p.Output.StdDev, top+step) {
			t.Fatal(step, p.Output.StdDev, top+step)
		}
		scaled := (top + step) / top
		if !nearly(p.Gradient[0], 3*scaled) || !nearly(p.Gradient[1], scaled) {
			t.Fatal(p.Gradient)
		}
	}
	p, err := materialsoptical.Corner(materialsoptical.SeamOutput{Gradients: [][]float64{{1, 1}, {2, 2}}}, []float64{0, 0}, names, nil)
	if err != nil || p.Output.StdDev != 0 || p.Output.Warning == nil || math.IsNaN(p.Gradient[0]) {
		t.Fatal(p, err)
	}
}

// Scenario: Jump availability.
func TestUncertainJump(t *testing.T) {
	u := []float64{0.1}
	names := []string{"a"}
	jump := materialsoptical.SeamOutput{Value: 1, Gradients: [][]float64{{1}, {2}}, Step: 0.011 * 0.2, Reason: "seam"}
	smooth := materialsoptical.SeamOutput{Value: 5, Gradients: [][]float64{{1}}}
	f, err := materialsoptical.Resolve([]materialsoptical.SeamOutput{jump, smooth}, u, names, nil)
	var ue *materialsoptical.UnavailableError
	if err != nil || !math.IsNaN(f[0].Value) || !math.IsNaN(f[0].StdDev) || !errors.As(f[0].Err, &ue) ||
		!strings.Contains(f[0].Err.Error(), "jump") || f[1].Err != nil || f[1].Value != 5 || !nearly(f[1].StdDev, 0.1) {
		t.Fatal(f, err)
	}
	f, err = materialsoptical.Resolve([]materialsoptical.SeamOutput{jump, jump}, u, names, nil)
	if !errors.As(err, &ue) || f[0].Err == nil {
		t.Fatal(f, err)
	}
	_, err = materialsoptical.Corner(materialsoptical.SeamOutput{Gradients: [][]float64{{1}}, Step: 1e-9}, []float64{0}, names, nil)
	if !errors.As(err, &ue) {
		t.Fatal(err)
	}
}
