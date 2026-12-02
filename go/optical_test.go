package materialsoptical

import (
	"errors"
	"math"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-materials-optical-rust/go/internal/fixture"
)

// replayCounts replays a tests/data table; counts are {value rows, error rows, rows with route X} per function.
func replayCounts[T Float](t *testing.T, name string, f func(string, []T) (out[T], error)) map[string][3]int {
	t.Helper()
	table := must(fixture.Read("../tests/data/" + name))
	require(t, strings.Join(table.Columns, "\t") == "function\targs\terror\to\tscale\tk\tx\tmono\tgroup", table.Columns)
	counts, s := map[string][3]int{}, replayState{last: map[string][2]float64{}}
	for _, r := range table.Rows {
		c := counts[r[0]]
		got, err := f(r[0], arguments[T](r[1]))
		if r[2] != "-" {
			c[1]++
			s.expect(errorMatches(r[2], err), r[1]+": expected "+r[2])
		} else if s.expect(err == nil, r[1]+": unexpected error"); err == nil {
			c[0]++
			if r[6] != "-" {
				c[2]++
			}
			floatChecks(r, got.Values, &s)
		}
		counts[r[0]] = c
	}
	require(t, len(s.failures) == 0, s.failures)
	t.Logf("%s: counts=%v worst=%g", name, counts, s.Worst)
	return counts
}

func replayFunction[T Float](t *testing.T, name string, want report, f func([]T, string) (out[T], error)) {
	t.Helper()
	r := replay[T](t, name, f)
	t.Logf("%s: %+v", name, r)
	require(t, r.Rows == want.Rows && r.ErrorRows == want.ErrorRows && r.XRows == want.XRows, name, r)
}

func nkRow[T Float](a []T, _ string) (out[T], error) {
	z, e := NkFromPermittivity(NewComplex(a[0], a[1]))
	if e == nil {
		invariant(z.Re >= 0 && z.Im >= 0)
	}
	return pair(z), e
}

func TestNkFromPermittivityReplays(t *testing.T) {
	replayFunction(t, "nk_from_permittivity", report{Rows: 16, ErrorRows: 5, XRows: 11}, nkRow[float64])
	replayFunction(t, "nk_from_permittivity", report{Rows: 16, ErrorRows: 7, XRows: 9}, nkRow[float32])
}

func TestPermittivityFromNkReplays(t *testing.T) {
	f := func(a []float64, _ string) (out[float64], error) {
		z, e := PermittivityFromNk(a[0], a[1])
		return pair(z), e
	}
	g := func(a []float32, _ string) (out[float32], error) {
		z, e := PermittivityFromNk(a[0], a[1])
		return pair(z), e
	}
	replayFunction(t, "permittivity_from_nk", report{Rows: 13, ErrorRows: 7, XRows: 6}, f)
	replayFunction(t, "permittivity_from_nk", report{Rows: 13, ErrorRows: 7, XRows: 6}, g)
}

func TestAbsorptionCoefficientReplays(t *testing.T) {
	f := func(a []float64, _ string) (out[float64], error) {
		y, e := AbsorptionCoefficient(a[0], a[1])
		return one(y), e
	}
	g := func(a []float32, _ string) (out[float32], error) {
		y, e := AbsorptionCoefficient(a[0], a[1])
		return one(y), e
	}
	replayFunction(t, "absorption_coefficient", report{Rows: 15, ErrorRows: 7, XRows: 8}, f)
	replayFunction(t, "absorption_coefficient", report{Rows: 15, ErrorRows: 8, XRows: 7}, g)
}

func TestPhotonEnergyEvAndWavelengthUmReplays(t *testing.T) {
	for _, name := range []string{"photon_energy_ev", "wavelength_um"} {
		fn := map[string]func(float64) (float64, error){"photon_energy_ev": PhotonEnergyEv[float64], "wavelength_um": WavelengthUm[float64]}[name]
		gn := map[string]func(float32) (float32, error){"photon_energy_ev": PhotonEnergyEv[float32], "wavelength_um": WavelengthUm[float32]}[name]
		replayFunction(t, name, report{Rows: 11, ErrorRows: 4, XRows: 7}, func(a []float64, _ string) (out[float64], error) { y, e := fn(a[0]); return one(y), e })
		replayFunction(t, name, report{Rows: 11, ErrorRows: 5, XRows: 6}, func(a []float32, _ string) (out[float32], error) { y, e := gn(a[0]); return one(y), e })
	}
}

func roundTripPermittivity[T Float](t *testing.T) {
	for _, p := range [][2]float64{{4, 0}, {2.5, 0.75}, {-9, 0.5}, {-1e6, 1e-4}, {-4, 0}, {0, 3}} {
		eps := NewComplex(T(p[0]), T(p[1]))
		z := must(NkFromPermittivity(eps))
		back := must(PermittivityFromNk(z.Re, z.Im))
		require(t, hypot(back.Re-eps.Re, back.Im-eps.Im) <= 16*epsilon[T]()*eps.Abs(), eps, back)
	}
	zero := must(NkFromPermittivity(NewComplex(T(0), T(0))))
	require(t, abs(zero.Re) <= 0 && abs(zero.Im) <= 0, zero)
	for _, x := range []float64{1e-20, 0.125, 0.75, 2, 64, 1e20} {
		back := must(WavelengthUm(must(PhotonEnergyEv(T(x)))))
		require(t, abs(back-T(x)) <= 4*epsilon[T]()*T(x), x, back)
	}
}

func TestPermittivityRoundTripsAndZeroIsExact(t *testing.T) {
	roundTripPermittivity[float64](t)
	roundTripPermittivity[float32](t)
}

func TestNkFromPermittivityErrorTypeAndName(t *testing.T) {
	for _, eps := range []Complex[float64]{NewComplex(math.NaN(), 0), NewComplex(1.0, -1.0), NewComplex(1, math.Inf(1))} {
		_, err := NkFromPermittivity(eps)
		var invalid *InvalidInputError
		require(t, errors.As(err, &invalid) && invalid.Name == "eps" && errors.Is(err, ErrInvalidInput), eps, err)
	}
}

func unitCall[T Float](name string, a []T) (out[T], error) {
	var y T
	var e error
	switch name {
	case "extinction_coefficient":
		y, e = ExtinctionCoefficient(a[0], a[1])
	case "wavenumber_per_cm":
		y, e = WavenumberPerCm(a[0])
	case "wavelength_from_wavenumber_um":
		y, e = WavelengthFromWavenumberUm(a[0])
	case "frequency_thz":
		y, e = FrequencyThz(a[0])
	default:
		y, e = WavelengthFromFrequencyUm(a[0])
	}
	return one(y), e
}

func ulpsApart[T Float](a, b T) float64 {
	d := math.Abs(float64(math.Float64bits(float64(a))) - float64(math.Float64bits(float64(b))))
	return d / forType[T](1<<29, 1.0)
}

func unitProperties[T Float](t *testing.T) {
	for _, l := range []T{0.1, 0.5, 1, 100, 1e4} {
		nu, f := must(WavenumberPerCm(l)), must(FrequencyThz(l))
		require(t, ulpsApart(must(WavelengthFromWavenumberUm(nu)), l) <= 2, l)
		require(t, ulpsApart(must(WavelengthFromFrequencyUm(f)), l) <= 2, l)
		require(t, ulpsApart(f/nu, T(0.0299792458)) <= 4, l)
		for _, k := range []T{0, 0.001, 1, 10} {
			require(t, ulpsApart(must(ExtinctionCoefficient(must(AbsorptionCoefficient(k, l)), l)), k) <= 4, k, l)
		}
	}
}

func TestOpticalUnitsOracleReplayAndPropertiesF64AndF32(t *testing.T) {
	names := []string{"wavenumber_per_cm", "wavelength_from_wavenumber_um", "frequency_thz", "wavelength_from_frequency_um"}
	check := func(c map[string][3]int) {
		require(t, c["extinction_coefficient"] == [3]int{6, 8, 6}, c)
		for _, n := range names {
			require(t, c[n] == [3]int{5, 5, 5}, n, c)
		}
	}
	check(replayCounts(t, "optical_units.tsv", unitCall[float64]))
	check(replayCounts(t, "optical_units_f32.tsv", unitCall[float32]))
	unitProperties[float64](t)
	unitProperties[float32](t)
}

func TestUnitConversionErrorsNameInputs(t *testing.T) {
	_, e := ExtinctionCoefficient(-1.0, 1)
	require(t, errorMatches("InvalidInput:alpha", e), e)
	_, e = FrequencyThz(0.0)
	require(t, errorMatches("InvalidInput:lambda_um", e), e)
	_, e = WavelengthFromFrequencyUm(5e-324)
	require(t, errorMatches("NoValue", e), e)
}
