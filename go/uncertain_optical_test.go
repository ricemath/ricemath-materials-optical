package materialsoptical

import (
	"errors"
	"math"
	"testing"
)

// numeric derivative of a plain scalar function along input i
func slope(f func(x []float64) float64, x []float64, i int) float64 {
	h := 1e-6 * math.Max(1, math.Abs(x[i]))
	a, b := append([]float64(nil), x...), append([]float64(nil), x...)
	a[i] += h
	b[i] -= h
	return (f(a) - f(b)) / (2 * h)
}

type scalarCase struct {
	name  string
	x     []float64
	plain func(x []float64) (float64, error)
	u     func(m []Measured) (Uncertain, error)
	p     func(v, s []float64, r [][]float64) (Propagated, error)
}

func scalarCases() []scalarCase {
	return []scalarCase{
		{
			"absorption",
			[]float64{0.3, 1.2},
			func(x []float64) (float64, error) { return AbsorptionCoefficient(x[0], x[1]) },
			func(m []Measured) (Uncertain, error) { return AbsorptionCoefficientU(m[0], m[1]) }, AbsorptionCoefficientPropagate,
		},
		{
			"extinction",
			[]float64{0.3, 1.2},
			func(x []float64) (float64, error) { return ExtinctionCoefficient(x[0], x[1]) },
			func(m []Measured) (Uncertain, error) { return ExtinctionCoefficientU(m[0], m[1]) }, ExtinctionCoefficientPropagate,
		},
		{
			"photon",
			[]float64{1.3},
			func(x []float64) (float64, error) { return PhotonEnergyEv(x[0]) },
			func(m []Measured) (Uncertain, error) { return PhotonEnergyEvU(m[0]) }, PhotonEnergyEvPropagate,
		},
		{
			"wavelength",
			[]float64{1.3},
			func(x []float64) (float64, error) { return WavelengthUm(x[0]) },
			func(m []Measured) (Uncertain, error) { return WavelengthUmU(m[0]) }, WavelengthUmPropagate,
		},
		{
			"wavenumber",
			[]float64{1.3},
			func(x []float64) (float64, error) { return WavenumberPerCm(x[0]) },
			func(m []Measured) (Uncertain, error) { return WavenumberPerCmU(m[0]) }, WavenumberPerCmPropagate,
		},
		{
			"fromwavenumber",
			[]float64{1300},
			func(x []float64) (float64, error) { return WavelengthFromWavenumberUm(x[0]) },
			func(m []Measured) (Uncertain, error) { return WavelengthFromWavenumberUmU(m[0]) }, WavelengthFromWavenumberUmPropagate,
		},
		{
			"frequency",
			[]float64{1.3},
			func(x []float64) (float64, error) { return FrequencyThz(x[0]) },
			func(m []Measured) (Uncertain, error) { return FrequencyThzU(m[0]) }, FrequencyThzPropagate,
		},
		{
			"fromfrequency",
			[]float64{230},
			func(x []float64) (float64, error) { return WavelengthFromFrequencyUm(x[0]) },
			func(m []Measured) (Uncertain, error) { return WavelengthFromFrequencyUmU(m[0]) }, WavelengthFromFrequencyUmPropagate,
		},
		{
			"groupindex",
			[]float64{0.6, 1.5, -0.02},
			func(x []float64) (float64, error) { return GroupIndex(x[0], x[1], x[2]) },
			func(m []Measured) (Uncertain, error) { return GroupIndexU(m[0], m[1], m[2]) }, GroupIndexPropagate,
		},
		{
			"gvd",
			[]float64{0.6, 0.3},
			func(x []float64) (float64, error) { return GroupVelocityDispersion(x[0], x[1]) },
			func(m []Measured) (Uncertain, error) { return GroupVelocityDispersionU(m[0], m[1]) }, GroupVelocityDispersionPropagate,
		},
		{
			"dispersion",
			[]float64{0.6, 0.3},
			func(x []float64) (float64, error) { return DispersionParameter(x[0], x[1]) },
			func(m []Measured) (Uncertain, error) { return DispersionParameterU(m[0], m[1]) }, DispersionParameterPropagate,
		},
		{
			"abbe",
			[]float64{1.5, 1.6, 1.4},
			func(x []float64) (float64, error) { return AbbeNumber(x[0], x[1], x[2]) },
			func(m []Measured) (Uncertain, error) { return AbbeNumberU(m[0], m[1], m[2]) }, AbbeNumberPropagate,
		},
		{
			"conrady",
			[]float64{0.7, 1.5, 0.01, 0.002},
			func(x []float64) (float64, error) { return Conrady(x[0], x[1], x[2], x[3]) },
			func(m []Measured) (Uncertain, error) { return ConradyU(m[0], m[1], m[2], m[3]) }, ConradyPropagate,
		},
	}
}

func TestScalarUncertainForms(t *testing.T) {
	for _, c := range scalarCases() {
		t.Run(c.name, func(t *testing.T) {
			want, err := c.plain(c.x)
			if err != nil {
				t.Fatal(err)
			}
			ms, sd := make([]Measured, len(c.x)), make([]float64, len(c.x))
			for i, v := range c.x {
				sd[i] = 0.01 * math.Abs(v)
				ms[i] = Measured{v, sd[i]}
			}
			u, err := c.u(ms)
			if err != nil {
				t.Fatal(err)
			}
			p, err := c.p(c.x, sd, nil)
			if err != nil {
				t.Fatal(err)
			}
			if math.Float64bits(u.Value) != math.Float64bits(want) || math.Float64bits(p.Output.Value) != math.Float64bits(want) {
				t.Fatalf("nominal bits differ: %v %v %v", u.Value, p.Output.Value, want)
			}
			if u.StdDev != p.Output.StdDev || u.StdDev <= 0 {
				t.Fatalf("std dev %v vs %v", u.StdDev, p.Output.StdDev)
			}
			// identity correlation gives the same result as no matrix
			id := make([][]float64, len(c.x))
			for i := range id {
				id[i] = make([]float64, len(c.x))
				id[i][i] = 1
			}
			q, err := c.p(c.x, sd, id)
			if err != nil || q.Output.StdDev != p.Output.StdDev {
				t.Fatalf("identity correlation: %v %v", q.Output.StdDev, err)
			}
			for i := range c.x {
				num := slope(func(x []float64) float64 { v, _ := c.plain(x); return v }, c.x, i)
				if math.Abs(num-p.Gradient[i]) > 1e-5*math.Max(1, math.Abs(num)) {
					t.Errorf("gradient %d: %v vs numeric %v", i, p.Gradient[i], num)
				}
			}
		})
	}
}

func TestUncertainPlainErrorsAndBadInputs(t *testing.T) {
	_, err := AbsorptionCoefficientU(Exact(-1), Exact(1))
	var in *InvalidInputError
	if !errors.As(err, &in) || in.Name != "k" {
		t.Fatalf("got %v", err)
	}
	_, err = AbbeNumberU(Exact(1.5), Exact(1.5), Exact(1.5))
	var nv *NoValueError
	if !errors.As(err, &nv) {
		t.Fatalf("got %v", err)
	}
	_, err = PhotonEnergyEvU(Measured{1, -1})
	var bs *BadStdDevError
	if !errors.As(err, &bs) || bs.Input != "lambda_um" {
		t.Fatalf("got %v", err)
	}
	_, err = AbsorptionCoefficientPropagate([]float64{1, 1}, []float64{0, 0}, [][]float64{{1, 0.5}, {0.4, 1}})
	var bc *BadCorrelationError
	if !errors.As(err, &bc) {
		t.Fatalf("got %v", err)
	}
	if _, err = AbsorptionCoefficientPropagate([]float64{1}, []float64{0}, nil); !errors.As(err, &bc) {
		t.Fatalf("length mismatch: %v", err)
	}
	// an exact input with an infinite slope is rejected only by Propagate
	if _, err = AbsorptionCoefficientU(Exact(1), Exact(1e-310)); err != nil {
		var nv *NoValueError
		if !errors.As(err, &nv) {
			t.Fatalf("got %v", err)
		}
	}
}

func TestUncertainWarnings(t *testing.T) {
	r, err := PhotonEnergyEvU(Measured{1, 0.6})
	if err != nil || r.Warning == nil || r.Warning.String() != "near_limit: lambda_um" {
		t.Fatalf("%v %v", r, err)
	}
	r, _ = PhotonEnergyEvU(Measured{1, 0.1})
	if r.Warning != nil {
		t.Fatalf("unexpected %v", r.Warning)
	}
	// abbe pole: n_f - n_c = 0.2 within two sd of 0.15
	r, err = AbbeNumberU(Exact(1.5), Measured{1.6, 0.11}, Exact(1.4))
	if err != nil || r.Warning == nil || r.Warning.Input != "n_f - n_c" {
		t.Fatalf("%v %v", r, err)
	}
	r, _ = AbbeNumberU(Exact(1.5), Measured{1.6, 0.01}, Exact(1.4))
	if r.Warning != nil {
		t.Fatalf("unexpected %v", r.Warning)
	}
}

func TestDrudeAndTaucSeams(t *testing.T) {
	plain, err := Drude(2.0, 1.5, 3.0, 0.5)
	if err != nil {
		t.Fatal(err)
	}
	d, err := DrudeU(Exact(2), Exact(1.5), Exact(3), Measured{0.5, 0.01})
	if err != nil || d.Re.Value != plain.Re || d.Im.Value != plain.Im || d.Re.Warning != nil {
		t.Fatalf("%+v %v", d, err)
	}
	d, _ = DrudeU(Measured{1.0, 0.3}, Exact(1.5), Exact(3), Measured{0.5, 0.1})
	if d.Re.Warning == nil || d.Re.Warning.Input != "omega - gamma" || d.Im.Warning == nil {
		t.Fatalf("%+v", d)
	}
	// Propagate gradients: re = eps - p^2/(w^2+g^2)
	dp, err := DrudePropagate([]float64{2, 1.5, 3, 0.5}, []float64{0.1, 0.1, 0.1, 0.1}, nil)
	if err != nil {
		t.Fatal(err)
	}
	den := 4.25
	if math.Abs(dp.Re.Gradient[0]-2*9*2/(den*den)) > 1e-12 || dp.Re.Gradient[1] != 1 {
		t.Fatalf("%v", dp.Re.Gradient)
	}
	if _, err := DrudeU(Exact(-1), Exact(1), Exact(1), Exact(1)); err == nil {
		t.Fatal("expected error")
	}
}

func TestTaucLorentzUncertain(t *testing.T) {
	x := []float64{2.0, 1.5, 2.0, 3.0, 0.5, 1.0}
	tp, err := TaucLorentz(x[0], x[1], x[2], x[3], x[4], x[5])
	if err != nil {
		t.Fatal(err)
	}
	tu, err := TaucLorentzU(Measured{2, 0.01}, Exact(1.5), Exact(2), Measured{3, 0.01}, Exact(0.5), Measured{1, 0.01})
	if err != nil || tu.Re.Value != tp.Re || tu.Im.Value != tp.Im || tu.Re.StdDev <= 0 {
		t.Fatalf("%+v %v", tu, err)
	}
	pr, err := TaucLorentzPropagate(x, []float64{.01, .01, .01, .01, .01, .01}, nil)
	if err != nil {
		t.Fatal(err)
	}
	for i := range x {
		f := func(y []float64) float64 { v, _ := TaucLorentz(y[0], y[1], y[2], y[3], y[4], y[5]); return v.Re }
		g := func(y []float64) float64 { v, _ := TaucLorentz(y[0], y[1], y[2], y[3], y[4], y[5]); return v.Im }
		if n := slope(f, x, i); math.Abs(n-pr.Re.Gradient[i]) > 1e-4*math.Max(1, math.Abs(n)) {
			t.Errorf("re grad %d: %v vs %v", i, pr.Re.Gradient[i], n)
		}
		if n := slope(g, x, i); math.Abs(n-pr.Im.Gradient[i]) > 1e-4*math.Max(1, math.Abs(n)) {
			t.Errorf("im grad %d: %v vs %v", i, pr.Im.Gradient[i], n)
		}
	}
	tw, _ := TaucLorentzU(Measured{1.0, 0.1}, Exact(1.5), Exact(2), Exact(3), Exact(0.5), Measured{1.05, 0.05})
	if tw.Re.Warning == nil || tw.Re.Warning.Input != "energy - eg" {
		t.Fatalf("%+v", tw)
	}
	tw, _ = TaucLorentzU(Exact(2), Exact(1.5), Exact(2), Measured{3, 0.1}, Measured{5.9, 0.1}, Exact(1))
	if tw.Re.Warning == nil || tw.Re.Warning.Input != "c - 2 e0" {
		t.Fatalf("%+v", tw)
	}
}

func TestComplexAndDerivativeForms(t *testing.T) {
	p, err := PermittivityFromNk(1.5, 0.1)
	if err != nil {
		t.Fatal(err)
	}
	u, err := PermittivityFromNkU(Measured{1.5, 0.01}, Measured{0.1, 0.01})
	pp, err2 := PermittivityFromNkPropagate([]float64{1.5, 0.1}, []float64{0.01, 0.01}, nil)
	if err != nil || err2 != nil || u.Re.Value != p.Re || u.Im.Value != p.Im || u.Re.StdDev != pp.Re.Output.StdDev {
		t.Fatalf("%+v %+v %v %v", u, pp, err, err2)
	}
	if pp.Im.Gradient[0] != 0.2 || pp.Re.Gradient[1] != -0.2 {
		t.Fatalf("%v", pp)
	}
	d, err := ConradyDerivatives(0.7, 1.5, 0.01, 0.002)
	if err != nil {
		t.Fatal(err)
	}
	du, err := ConradyDerivativesU(Measured{0.7, 0.01}, Exact(1.5), Exact(0.01), Exact(0.002))
	if err != nil || du.N.Value != d[0] || du.Dn.Value != d[1] || du.D2n.Value != d[2] || du.Dn.StdDev <= 0 {
		t.Fatalf("%+v %v", du, err)
	}
	dp, err := ConradyDerivativesPropagate([]float64{0.7, 1.5, 0.01, 0.002}, []float64{0.01, 0, 0, 0}, nil)
	if err != nil || dp.Dn.Output.StdDev != du.Dn.StdDev {
		t.Fatalf("%+v %v", dp, err)
	}
	if _, err = ConradyDerivativesU(Exact(-1), Exact(1), Exact(1), Exact(1)); err == nil {
		t.Fatal("expected error")
	}
}

func TestRefractiveIndexUncertain(t *testing.T) {
	m := Find("fused_silica")
	want, _ := RefractiveIndex(m, 0.6)
	u, err := RefractiveIndexU(m, Measured{0.6, 0.001})
	p, err2 := RefractiveIndexPropagate(m, []float64{0.6}, []float64{0.001}, nil)
	if err != nil || err2 != nil || u.Value != want || u.StdDev != p.Output.StdDev || u.Warning != nil {
		t.Fatalf("%v %v %v %v", u, p, err, err2)
	}
	h := 1e-6
	a, _ := RefractiveIndex(m, 0.6+h)
	b, _ := RefractiveIndex(m, 0.6-h)
	if math.Abs(p.Gradient[0]-(a-b)/(2*h)) > 1e-6 {
		t.Fatalf("slope %v", p.Gradient[0])
	}
	// every record gives a finite slope inside its range
	for i := 0; i < 13; i++ {
		mm := NewMaterial(i)
		x := (mm.RangeUm[0] + mm.RangeUm[1]) / 2
		q, err := RefractiveIndexPropagate(mm, []float64{x}, []float64{0}, nil)
		if err != nil || math.IsNaN(q.Gradient[0]) {
			t.Fatalf("%s: %v %v", mm.Name, q, err)
		}
	}
	// near the range end: warning, nominal still returned
	r, err := RefractiveIndexU(m, Measured{0.21, 0.01})
	if err != nil || r.Warning == nil || r.Warning.Input != "lambda_um" {
		t.Fatalf("%v %v", r, err)
	}
	// out of range: same typed error as the plain call
	_, err = RefractiveIndexU(m, Exact(0.1))
	var in *InvalidInputError
	if !errors.As(err, &in) || in.Name != "lambda_um" {
		t.Fatalf("%v", err)
	}
}
