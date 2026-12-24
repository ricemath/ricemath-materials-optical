package materialsoptical

import (
	"bytes"
	"errors"
	"math"
	"os"
	"strconv"
	"strings"
	"testing"

	"ricemath.com/materials-optical/internal/fixture"
)

// comp is one output component of a U or Propagate call.
type comp struct {
	out  Uncertain
	grad []float64
	err  error
}

func cOf(u Uncertain) comp       { return comp{out: u} }
func cField(f Field) comp        { return comp{out: f.Uncertain, err: f.Err} }
func cProp(p Propagated) comp    { return comp{out: p.Output, grad: p.Gradient} }
func cPF(p PropagatedField) comp { return comp{out: p.Output, grad: p.Gradient, err: p.Err} }

// replayCall runs the U form or the Propagate form of one function.
type replayCall struct {
	u func(m []Measured) ([]comp, error)
	p func(v, s []float64, r [][]float64) ([]comp, error)
}

func scalarCall(
	fu func(m []Measured) (Uncertain, error),
	fp func(v, s []float64, r [][]float64) (Propagated, error),
) replayCall {
	return replayCall{
		u: func(m []Measured) ([]comp, error) {
			r, err := fu(m)
			return []comp{cOf(r)}, err
		},
		p: func(v, s []float64, r [][]float64) ([]comp, error) {
			x, err := fp(v, s, r)
			return []comp{cProp(x)}, err
		},
	}
}

func complexCall(
	fu func(m []Measured) (ComplexU, error),
	fp func(v, s []float64, r [][]float64) (ComplexPropagated, error),
) replayCall {
	return replayCall{
		u: func(m []Measured) ([]comp, error) {
			r, err := fu(m)
			return []comp{cField(r.Re), cField(r.Im)}, err
		},
		p: func(v, s []float64, r [][]float64) ([]comp, error) {
			x, err := fp(v, s, r)
			return []comp{cPF(x.Re), cPF(x.Im)}, err
		},
	}
}

func replayCalls(material int) map[string]replayCall {
	mat := NewMaterial(material)
	return map[string]replayCall{
		"conrady": scalarCall(
			func(m []Measured) (Uncertain, error) { return ConradyU(m[0], m[1], m[2], m[3]) }, ConradyPropagate),
		"group_index": scalarCall(
			func(m []Measured) (Uncertain, error) { return GroupIndexU(m[0], m[1], m[2]) }, GroupIndexPropagate),
		"group_velocity_dispersion": scalarCall(
			func(m []Measured) (Uncertain, error) { return GroupVelocityDispersionU(m[0], m[1]) }, GroupVelocityDispersionPropagate),
		"dispersion_parameter": scalarCall(
			func(m []Measured) (Uncertain, error) { return DispersionParameterU(m[0], m[1]) }, DispersionParameterPropagate),
		"abbe_number": scalarCall(
			func(m []Measured) (Uncertain, error) { return AbbeNumberU(m[0], m[1], m[2]) }, AbbeNumberPropagate),
		"absorption_coefficient": scalarCall(
			func(m []Measured) (Uncertain, error) { return AbsorptionCoefficientU(m[0], m[1]) }, AbsorptionCoefficientPropagate),
		"extinction_coefficient": scalarCall(
			func(m []Measured) (Uncertain, error) { return ExtinctionCoefficientU(m[0], m[1]) }, ExtinctionCoefficientPropagate),
		"photon_energy_ev": scalarCall(
			func(m []Measured) (Uncertain, error) { return PhotonEnergyEvU(m[0]) }, PhotonEnergyEvPropagate),
		"wavelength_um": scalarCall(
			func(m []Measured) (Uncertain, error) { return WavelengthUmU(m[0]) }, WavelengthUmPropagate),
		"wavenumber_per_cm": scalarCall(
			func(m []Measured) (Uncertain, error) { return WavenumberPerCmU(m[0]) }, WavenumberPerCmPropagate),
		"wavelength_from_wavenumber_um": scalarCall(
			func(m []Measured) (Uncertain, error) { return WavelengthFromWavenumberUmU(m[0]) }, WavelengthFromWavenumberUmPropagate),
		"frequency_thz": scalarCall(
			func(m []Measured) (Uncertain, error) { return FrequencyThzU(m[0]) }, FrequencyThzPropagate),
		"wavelength_from_frequency_um": scalarCall(
			func(m []Measured) (Uncertain, error) { return WavelengthFromFrequencyUmU(m[0]) }, WavelengthFromFrequencyUmPropagate),
		"refractive_index": scalarCall(
			func(m []Measured) (Uncertain, error) { return RefractiveIndexU(mat, m[0]) },
			func(v, s []float64, r [][]float64) (Propagated, error) { return RefractiveIndexPropagate(mat, v, s, r) }),
		"nk_from_permittivity": complexCall(
			func(m []Measured) (ComplexU, error) { return NkFromPermittivityU(m[0], m[1]) }, NkFromPermittivityPropagate),
		"permittivity_from_nk": complexCall(
			func(m []Measured) (ComplexU, error) { return PermittivityFromNkU(m[0], m[1]) }, PermittivityFromNkPropagate),
		"drude": complexCall(
			func(m []Measured) (ComplexU, error) { return DrudeU(m[0], m[1], m[2], m[3]) }, DrudePropagate),
		"tauc_lorentz": complexCall(
			func(m []Measured) (ComplexU, error) { return TaucLorentzU(m[0], m[1], m[2], m[3], m[4], m[5]) }, TaucLorentzPropagate),
		"conrady_derivatives": {
			u: func(m []Measured) ([]comp, error) {
				r, err := ConradyDerivativesU(m[0], m[1], m[2], m[3])
				return []comp{cField(r.N), cField(r.Dn), cField(r.D2n)}, err
			},
			p: func(v, s []float64, r [][]float64) ([]comp, error) {
				x, err := ConradyDerivativesPropagate(v, s, r)
				return []comp{cPF(x.N), cPF(x.Dn), cPF(x.D2n)}, err
			},
		},
	}
}

func csvFloats(t testing.TB, s string) []float64 {
	t.Helper()
	parts := strings.Split(s, ",")
	out := make([]float64, 0, len(parts))
	for _, f := range parts {
		v, err := strconv.ParseFloat(f, 64)
		if err != nil {
			t.Fatalf("bad number %q: %v", f, err)
		}
		out = append(out, v)
	}
	return out
}

// runReplay calls the named function, "<base>_u" or "<base>_propagate".
func runReplay(name string, material int, args, sigma []float64) ([]comp, error) {
	base, linked := strings.TrimSuffix(name, "_u"), false
	if strings.HasSuffix(name, "_propagate") {
		base, linked = strings.TrimSuffix(name, "_propagate"), true
	}
	call, ok := replayCalls(material)[base]
	if !ok {
		return nil, errors.New("unknown reference " + name)
	}
	if !linked {
		m := make([]Measured, len(args))
		for i := range args {
			var err error
			if m[i], err = NewMeasured(args[i], sigma[i]); err != nil {
				return nil, err
			}
		}
		return call.u(m)
	}
	r := make([][]float64, len(args))
	for i := range r {
		r[i] = make([]float64, len(args))
		for j := range r[i] {
			r[i][j] = 0.25
		}
		r[i][i] = 1
	}
	return call.p(args, sigma, r)
}

func within(got, want, tol float64) bool {
	return math.Abs(got-want) <= tol*math.Abs(want)+1e-13
}

func TestUncertainReferenceReplay(t *testing.T) {
	table, err := fixture.Read("testdata/uncertain_reference.tsv")
	if err != nil {
		t.Fatal(err)
	}
	seen := map[string]bool{}
	for _, row := range table.Rows {
		name := row[0]
		material, _ := strconv.Atoi(row[1])
		args, sigma := csvFloats(t, row[2]), csvFloats(t, row[3])
		index, _ := strconv.Atoi(row[4])
		tol := csvFloats(t, row[8])[0]
		res, err := runReplay(name, material, args, sigma)
		if err != nil || index >= len(res) {
			t.Fatalf("%s: err %v, components %d", name, err, len(res))
		}
		c := res[index]
		if c.err != nil {
			t.Fatalf("%s[%d]: %v", name, index, c.err)
		}
		if want := csvFloats(t, row[5])[0]; !within(c.out.Value, want, tol) {
			t.Errorf("%s[%d] value %g != %g", name, index, c.out.Value, want)
		}
		if want := csvFloats(t, row[7])[0]; !within(c.out.StdDev, want, tol) {
			t.Errorf("%s[%d] std_dev %g != %g", name, index, c.out.StdDev, want)
		}
		if strings.HasSuffix(name, "_propagate") {
			want := csvFloats(t, row[6])
			if len(c.grad) != len(want) {
				t.Fatalf("%s[%d] gradient length %d != %d", name, index, len(c.grad), len(want))
			}
			for i := range want {
				if !within(c.grad[i], want[i], tol) {
					t.Errorf("%s[%d] gradient %d: %g != %g", name, index, i, c.grad[i], want[i])
				}
			}
		}
		seen[name] = true
	}
	for base := range replayCalls(0) {
		if !seen[base+"_u"] || !seen[base+"_propagate"] {
			t.Errorf("reference table omits %s", base)
		}
	}
}

// The Go module may be used alone, so it holds a copy of the canonical table.
func TestUncertainReferenceCopyIsByteIdentical(t *testing.T) {
	canonical, err := os.ReadFile("../tests/data/uncertain_reference.tsv")
	if err != nil {
		t.Skip("canonical table absent in a standalone module")
	}
	local, err := os.ReadFile("testdata/uncertain_reference.tsv")
	if err != nil {
		t.Fatal(err)
	}
	if !bytes.Equal(canonical, local) {
		t.Fatal("go/testdata/uncertain_reference.tsv differs from tests/data/uncertain_reference.tsv")
	}
}

type limitCase struct {
	name    string
	v       []float64
	bounded []bool
	inputs  []string
}

// limitCases mirror boundary_cases of tests/uncertain.rs: a bounded input names itself in the warning.
func limitCases() []limitCase {
	return []limitCase{
		{"conrady_u", []float64{1, 1.5, 0.01, 0.001}, []bool{true, false, false, false}, []string{"lambda", "a", "b", "c"}},
		{"conrady_derivatives_u", []float64{1, 1.5, 0.01, 0.001}, []bool{true, false, false, false}, []string{"lambda", "a", "b", "c"}},
		{"group_index_u", []float64{2, 1.5, -0.25}, []bool{true, true, false}, []string{"lambda", "n", "dn_dlambda"}},
		{"group_velocity_dispersion_u", []float64{1, 0.01}, []bool{true, false}, []string{"lambda", "d2n_dlambda2"}},
		{"dispersion_parameter_u", []float64{1, 0.01}, []bool{true, false}, []string{"lambda", "d2n_dlambda2"}},
		{"photon_energy_ev_u", []float64{1}, []bool{true}, []string{"lambda_um"}},
		{"drude_u", []float64{1, 1.5, 2, 0.5}, []bool{true, false, true, true}, []string{"omega", "eps_inf", "omega_p", "gamma"}},
	}
}

func TestUncertainWarningsNameTheInput(t *testing.T) {
	for _, c := range limitCases() {
		for i, bounded := range c.bounded {
			if !bounded {
				continue
			}
			v, s := append([]float64(nil), c.v...), make([]float64, len(c.v))
			v[i], s[i] = 0.001, 0.001
			res, err := runReplay(c.name, 0, v, s)
			if err != nil {
				t.Fatalf("%s: %v", c.name, err)
			}
			for _, r := range res {
				if r.out.Warning == nil || r.out.Warning.Input != c.inputs[i] {
					t.Errorf("%s input %d: warning %v, want %s", c.name, i, r.out.Warning, c.inputs[i])
				}
			}
		}
	}
	for i := 0; NewMaterial(i) != nil; i++ {
		m := NewMaterial(i)
		for _, w := range m.RangeUm {
			u, err := RefractiveIndexU(m, Measured{w, 0.0001})
			if err != nil || u.Warning == nil || u.Warning.Input != "lambda_um" {
				t.Errorf("material %d edge %g: %v %v", i, w, u.Warning, err)
			}
		}
	}
}

func TestUncertainDisplayAndPlainErrors(t *testing.T) {
	var bs *BadStdDevError
	if _, err := NewMeasured(1, -0.1); !errors.As(err, &bs) || err.Error() != "std_dev is negative, infinite or NaN" {
		t.Errorf("bad std_dev: %v", err)
	}
	if _, err := NewMeasured(math.NaN(), 0.1); err != nil {
		t.Errorf("a NaN value passes: %v", err)
	}
	w := &Warning{Kind: "near_limit", Input: "lambda"}
	if got := (Uncertain{Value: 1, StdDev: 0.1, Warning: w}).String(); got != "1 +/- 0.1 (warning: near_limit: lambda)" {
		t.Errorf("display %q", got)
	}
	if got := (&UnavailableError{"lambda has no slope"}).Error(); got != "unavailable: lambda has no slope" {
		t.Errorf("unavailable text %q", got)
	}
	_, err := PhotonEnergyEvU(Exact(-1))
	_, plain := PhotonEnergyEv(-1.0)
	var in *InvalidInputError
	if !errors.As(err, &in) || !errors.Is(err, ErrInvalidInput) || plain == nil || err.Error() != plain.Error() {
		t.Errorf("plain error: %v vs %v", err, plain)
	}
}

func TestUncertainCorrelationAndUnavailable(t *testing.T) {
	v, u := []float64{1, 2, 0.5}, []float64{0.1, 0.1, 0.1}
	ones := [][]float64{{1, 1, 1}, {1, 1, 1}, {1, 1, 1}}
	if p, err := GroupIndexPropagate(v, u, ones); err != nil || !within(p.Output.StdDev, 0.05, 1e-14) {
		t.Errorf("rank-deficient matrix: %v %v", p.Output.StdDev, err)
	}
	nan := math.NaN()
	for _, bad := range [][][]float64{
		{{2, 0, 0}, {0, 1, 0}, {0, 0, 1}},
		{{1, 0.2, 0}, {0, 1, 0}, {0, 0, 1}},
		{{1, 0.9, 0.9}, {0.9, 1, -0.9}, {0.9, -0.9, 1}},
		{{1, nan, 0}, {0, 1, 0}, {0, 0, 1}},
	} {
		var bc *BadCorrelationError
		if _, err := GroupIndexPropagate(v, u, bad); !errors.As(err, &bc) {
			t.Errorf("matrix %v: %v", bad, err)
		}
	}
	var bs *BadStdDevError
	if _, err := GroupIndexPropagate(v, []float64{-1, 0.1, 0.1}, nil); !errors.As(err, &bs) || bs.Input != "lambda" {
		t.Errorf("negative std_dev: %v", err)
	}
}

func TestUncertainUnavailableOutputs(t *testing.T) {
	d, err := ConradyDerivativesPropagate([]float64{1e-80, 1.5, 0, 0}, make([]float64, 4), nil)
	var un *UnavailableError
	if err != nil || d.N.Err != nil || !errors.As(d.Dn.Err, &un) || !errors.As(d.D2n.Err, &un) {
		t.Errorf("partial unavailable: %+v %v", d, err)
	}
	if !math.IsNaN(d.Dn.Field().StdDev) {
		t.Errorf("an unavailable output holds NaN")
	}
	du, err := ConradyDerivativesU(Exact(1e-80), Measured{1.5, 0.1}, Exact(0), Exact(0))
	if err != nil || du.N.Err != nil || du.Dn.Err != nil || du.D2n.Err != nil {
		t.Errorf("uncertain derivative outputs: %+v %v", du, err)
	}
	e, err := ConradyU(Exact(1e-80), Exact(1.5), Exact(0), Exact(0))
	if err != nil || e.StdDev != 0 {
		t.Errorf("exact inputs: %v %v", e, err)
	}
	z, err := DrudePropagate([]float64{1, 1.5, 0, 0}, make([]float64, 4), nil)
	if err != nil || z.Re.Err != nil || z.Im.Err != nil {
		t.Errorf("drude: %+v %v", z, err)
	}
	for _, x := range []float64{0.999, 1, 1.001} {
		z, err := TaucLorentzU(Measured{x, 0.001}, Exact(1.5), Exact(2), Exact(3), Exact(0.5), Exact(1))
		if err != nil || z.Re.Err != nil || z.Im.Err != nil {
			t.Errorf("tauc-lorentz %g: %+v %v", x, z, err)
		}
	}
}

func TestDocsGoUncertaintyComesAfterThePlainExample(t *testing.T) {
	doc := string(repoFile(t, "docs/go.md"))
	plain, section, found := strings.Cut(doc, "\n## Optional uncertainty\n")
	if !found {
		t.Fatal("missing optional uncertainty section")
	}
	if strings.Contains(strings.ToLower(plain), "uncertain") {
		t.Error("text before the uncertainty section mentions uncertainty")
	}
	for _, want := range []string{"PhotonEnergyEv(1.55)", "PhotonEnergyEvU(", "Plain calls do not change."} {
		if !strings.Contains(section, want) {
			t.Errorf("uncertainty section lacks %q", want)
		}
	}
}
