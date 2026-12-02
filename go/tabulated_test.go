package materialsoptical

import (
	"math"
	"os"
	"path/filepath"
	"regexp"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-materials-optical-rust/go/internal/fixture"
)

func interpolateRow[T Float](a []T, _ string) (out[T], error) {
	z, e := InterpolateNk(a[0], rowsOf[T, [3]T](a[1:]))
	return pair(z), e
}

func interpolateReplays[T Float](t *testing.T) {
	want := forType[T](report{Rows: 21, ErrorRows: 11, XRows: 10}, report{Rows: 21, ErrorRows: 10, XRows: 11})
	replayFunction(t, "interpolate_nk", want, interpolateRow[T])
}

func TestInterpolateNkReplays(t *testing.T) {
	interpolateReplays[float64](t)
	interpolateReplays[float32](t)
}

func kkReplays[T Float](t *testing.T) {
	name := forType[T]("kk_table_f32.tsv", "kk_table.tsv")
	table := must(fixture.Read("../tests/data/" + name))
	require(t, strings.Join(table.Columns, "\t") == "function\targs\terror\to\tscale\tk\tx\tmono\tgroup")
	s := replayState{last: make(map[string][2]float64)}
	for _, r := range table.Rows {
		require(t, r[0] == "kk_eps1")
		a := arguments[T](r[1])
		y, e := KkEps1(a[0], a[1], rowsOf[T, [2]T](a[2:]))
		s.Rows++
		if r[2] != "-" {
			s.ErrorRows++
			require(t, errorMatches(r[2], e), r, e)
			continue
		}
		require(t, e == nil, r, e)
		k, scale := numbers(r[5])[0], numbers(r[4])[0]
		require(t, k >= 16 && math.Abs(math.Log2(k)-math.Trunc(math.Log2(k))) <= 0x1p-52, r)
		require(t, math.Abs(numbers(r[6])[0]-numbers(r[3])[0]) <= 1e-8*scale, r)
		s.XRows++
		floatChecks(r, []T{y}, &s)
	}
	require(t, s.Rows == 23 && s.ErrorRows == 12 && s.XRows == 11 && len(s.failures) == 0, s)
	t.Logf("%s: %+v", name, s.report)
}

// Given generated loss tables, when transformed, then oracle bounds and error kinds hold.
func TestKkEps1OracleReplays(t *testing.T) { kkReplays[float64](t); kkReplays[float32](t) }

func kkProperties[T Float](t *testing.T) {
	zero := [][2]T{{1, 0}, {2, 0}}
	for _, bg := range []T{-2, T(math.Copysign(0, -1))} {
		for _, e := range []T{0.5, 1, 1.5, 2, 4} {
			got, err := KkEps1(e, bg, zero)
			require(t, err == nil && bits(got) == bits(bg), e, got, err)
		}
	}
	table := [][2]T{{1, 0}, {2, 1}, {3, 0}}
	for _, e := range []T{0.5, 4} {
		got, err := KkEps1(e, -2, table)
		require(t, err == nil && ((e < 1 && got > -2) || (e > 3 && got < -2)), e, got, err)
	}
	_, err := KkEps1(T(0), T(math.MaxFloat32), nil)
	require(t, errName(err) == "energy", err)
}

func TestKkEps1BackgroundAndExteriorSigns(t *testing.T) {
	kkProperties[float64](t)
	kkProperties[float32](t)
}

func nkTable[T Float]() [][3]T {
	return [][3]T{{0.375, 1.5, 0.25}, {0.5, 2.25, 0.125}, {1, 1.25, 0}, {3, 1.75, 4}}
}

func nkNodes[T Float](t *testing.T) {
	table := nkTable[T]()
	for _, r := range table {
		z, e := InterpolateNk(r[0], table)
		require(t, e == nil && bits(z.Re) == bits(r[1]) && bits(z.Im) == bits(r[2]), r, z, e)
	}
}

func nkBounds[T Float](t *testing.T) {
	table := nkTable[T]()
	for i := 1; i < len(table); i++ {
		a, b := table[i-1], table[i]
		for step := 0; step <= 64; step++ {
			lambda := fma(b[0]-a[0], T(float64(step)/64), a[0])
			z, e := InterpolateNk(lambda, table)
			require(t, e == nil, e)
			for j, v := range []T{z.Re, z.Im} {
				require(t, (a[j+1] <= v && v <= b[j+1]) || (b[j+1] <= v && v <= a[j+1]), lambda, z)
			}
		}
	}
}

func TestInterpolateNkNodesReturnTheirRows(t *testing.T) { nkNodes[float64](t); nkNodes[float32](t) }

func TestInterpolateNkResultsLieBetweenTheNodes(t *testing.T) {
	nkBounds[float64](t)
	nkBounds[float32](t)
}

func nkInvalid[T Float](t *testing.T) {
	for _, v := range []T{T(0.375) - epsilon[T](), 0.1, T(3) + T(4)*epsilon[T](), 10} {
		_, e := InterpolateNk(v, nkTable[T]())
		require(t, errName(e) == "lambda", v, e)
	}
	for _, table := range [][][3]T{nil, {{0.5, 1.5, 0}}} {
		_, e := InterpolateNk(T(0.5), table)
		require(t, errName(e) == "table", e)
	}
}

func TestInterpolateNkOutsideAndShortTables(t *testing.T) {
	nkInvalid[float64](t)
	nkInvalid[float32](t)
}

func TestInterpolateNkRulesInOrder(t *testing.T) {
	for _, c := range []struct {
		lambda float64
		table  [][3]float64
		name   string
	}{
		{-1, nil, "lambda"},
		{1, [][3]float64{{0, 1.5, 0}}, "table"},
		{1, [][3]float64{{2, 1.5, 0}, {2, 1.5, 0}}, "table"},
		{9, [][3]float64{{1, 1.5, 0}, {2, 1.5, 0}, {1.5, 1.5, 0}}, "table"},
	} {
		_, e := InterpolateNk(c.lambda, c.table)
		require(t, errName(e) == c.name, c, e)
	}
}

// Given public Rust modules, when function names are collected, then every name
// has a compiled Go function value and no mapping names a missing Rust function.
func TestEveryRustFunctionHasAGoFunction(t *testing.T) {
	ports := map[string]any{
		"brendel_bormann": BrendelBormann[float64],
		"cauchy":          Cauchy[float64], "conrady": Conrady[float64], "herzberger": Herzberger[float64],
		"cauchy_derivatives": CauchyDerivatives[float64], "conrady_derivatives": ConradyDerivatives[float64], "herzberger_derivatives": HerzbergerDerivatives[float64],
		"group_index": GroupIndex[float64], "group_velocity_dispersion": GroupVelocityDispersion[float64], "dispersion_parameter": DispersionParameter[float64], "abbe_number": AbbeNumber[float64],
		"gas": Gas[float64], "retro": Retro[float64], "exotic": Exotic[float64],
		"gas_derivatives": GasDerivatives[float64], "retro_derivatives": RetroDerivatives[float64], "exotic_derivatives": ExoticDerivatives[float64],
		"evaluate": Evaluate[float64], "parse_formula": ParseFormula[float64], "parse_tabulated": ParseTabulated[float64],
		"material": NewMaterial, "find": Find, "refractive_index": RefractiveIndex[float64],
		"nk_from_permittivity": NkFromPermittivity[float64], "permittivity_from_nk": PermittivityFromNk[float64],
		"absorption_coefficient": AbsorptionCoefficient[float64], "photon_energy_ev": PhotonEnergyEv[float64], "wavelength_um": WavelengthUm[float64],
		"extinction_coefficient": ExtinctionCoefficient[float64], "wavenumber_per_cm": WavenumberPerCm[float64], "wavelength_from_wavenumber_um": WavelengthFromWavenumberUm[float64],
		"frequency_thz": FrequencyThz[float64], "wavelength_from_frequency_um": WavelengthFromFrequencyUm[float64],
		"drude": Drude[float64], "lorentz": Lorentz[float64], "drude_lorentz": DrudeLorentz[float64], "tauc_lorentz": TaucLorentz[float64],
		"polynomial": Polynomial[float64], "formula4": Formula4[float64], "polynomial_derivatives": PolynomialDerivatives[float64], "formula4_derivatives": Formula4Derivatives[float64],
		"sellmeier": Sellmeier[float64], "sellmeier2": Sellmeier2[float64], "sellmeier_derivatives": SellmeierDerivatives[float64],
		"interpolate_nk": InterpolateNk[float64], "kk_eps1": KkEps1[float64],
	}
	pattern := regexp.MustCompile(`(?m)^pub fn ([a-z0-9_]+)`)
	seen := make(map[string]bool)
	for _, module := range []string{"brendel_bormann", "cauchy", "derived", "forms", "formula", "loader", "materials", "optical", "oscillator", "polynomial", "sellmeier", "tabulated"} {
		data, e := os.ReadFile(filepath.Clean("../src/" + module + ".rs"))
		require(t, e == nil, e)
		source, _, _ := strings.Cut(string(data), "#[cfg(test)]")
		for _, match := range pattern.FindAllStringSubmatch(source, -1) {
			name := match[1]
			require(t, !seen[name], "duplicate Rust function", name)
			seen[name] = true
			require(t, ports[name] != nil, "missing Go port", name)
		}
	}
	require(t, len(ports) == 46 && len(seen) == len(ports), len(ports), len(seen))
	for name := range ports {
		require(t, seen[name], "mapping without Rust function", name)
	}
}
