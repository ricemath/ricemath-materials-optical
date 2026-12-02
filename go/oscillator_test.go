package materialsoptical

import (
	"errors"
	"testing"
)

func drudeRow[T Float](a []T, _ string) (out[T], error) {
	z, e := Drude(a[0], a[1], a[2], a[3])
	return pair(z), e
}

func lorentzRow[T Float](a []T, _ string) (out[T], error) {
	z, e := Lorentz(a[0], a[1], rowsOf[T, [3]T](a[2:]))
	return pair(z), e
}

// drudeLorentzRow pads a trailing partial row so the API can validate its NaN.
func drudeLorentzRow[T Float](a []T, _ string) (out[T], error) {
	flat := append([]T{}, a[4:]...)
	for len(flat)%3 != 0 {
		flat = append(flat, 0)
	}
	z, e := DrudeLorentz(a[0], a[1], a[2], a[3], rowsOf[T, [3]T](flat))
	return pair(z), e
}

func TestDrudeReplays(t *testing.T) {
	replayFunction(t, "drude", report{Rows: 24, ErrorRows: 12, XRows: 12}, drudeRow[float64])
	replayFunction(t, "drude", report{Rows: 24, ErrorRows: 12, XRows: 12}, drudeRow[float32])
}

func TestLorentzReplays(t *testing.T) {
	replayFunction(t, "lorentz", report{Rows: 22, ErrorRows: 10, XRows: 12}, lorentzRow[float64])
	replayFunction(t, "lorentz", report{Rows: 22, ErrorRows: 11, XRows: 11}, lorentzRow[float32])
}

func TestDrudeLorentzReplays(t *testing.T) {
	replayFunction(t, "drude_lorentz", report{Rows: 25, ErrorRows: 15, XRows: 10}, drudeLorentzRow[float64])
	replayFunction(t, "drude_lorentz", report{Rows: 25, ErrorRows: 15, XRows: 10}, drudeLorentzRow[float32])
}

// absorbingRows replays value rows with nonnegative strengths and checks Im >= 0.
func absorbingRows[T Float](t *testing.T) {
	calls := map[string]struct {
		f      func([]T, string) (out[T], error)
		offset int
	}{"drude": {drudeRow[T], -1}, "lorentz": {lorentzRow[T], 2}, "drude_lorentz": {drudeLorentzRow[T], 4}}
	seen := 0
	for _, r := range rows[T]() {
		c, ok := calls[r[0]]
		if !ok || r[2] != "-" {
			continue
		}
		a := arguments[T](r[1])
		negative := false
		for i := c.offset; c.offset >= 0 && i+2 < len(a); i += 3 {
			negative = negative || a[i] < 0
		}
		if negative {
			continue
		}
		y, e := c.f(a, r[1])
		require(t, e == nil && y.Values[1] >= 0, r[0], r[1], y, e)
		seen++
	}
	require(t, seen > 0, "no absorbing rows")
}

func TestFixtureValuesAreAbsorbing(t *testing.T) {
	absorbingRows[float64](t)
	absorbingRows[float32](t)
}

func modelProperties[T Float](t *testing.T) {
	for _, omega := range []T{0.125, 0.5, 1, 2, 8} {
		require(t, abs(must(Drude(omega, 2, 3, 0)).Im) <= 0, omega)
		for _, f0 := range []T{0, 0.25, 0.7, 1, 2} {
			for _, gamma := range []T{0, 0.125, 2} {
				a := must(DrudeLorentz(omega, 3, f0, gamma, nil))
				b := must(Drude(omega, 1, 3*sqrt(f0), gamma))
				bound := 8 * epsilon[T]() * (1 + a.Abs() + b.Abs())
				require(t, abs(a.Re-b.Re) <= bound && abs(a.Im-b.Im) <= bound, omega, f0, gamma)
			}
		}
	}
	for _, strength := range []T{0, 1, -1} {
		_, e := Lorentz[T](1, 1, [][3]T{{strength, 1, 0}})
		require(t, errors.Is(e, ErrNoValue), strength, e)
	}
}

func TestLimitingModelsAndPoles(t *testing.T) {
	modelProperties[float64](t)
	modelProperties[float32](t)
}

func taucRow[T Float](name string, a []T) (out[T], error) {
	z, e := TaucLorentz(a[0], a[1], a[2], a[3], a[4], a[5])
	if e == nil {
		invariant(z.Im >= 0 && (a[0] > a[5] || abs(z.Im) <= 0))
	}
	return pair(z), e
}

func TestTaucLorentzOracleReplays(t *testing.T) {
	c := replayCounts(t, "tauc_lorentz.tsv", taucRow[float64])["tauc_lorentz"]
	require(t, c == [3]int{16, 14, 16}, c)
	c = replayCounts(t, "tauc_lorentz_f32.tsv", taucRow[float32])["tauc_lorentz"]
	require(t, c == [3]int{15, 15, 15}, c)
}

func TestTaucLorentzThresholdAndHighEnergyLimits(t *testing.T) {
	at := must(TaucLorentz(1.0, 1, 2, 3, 0.5, 1))
	for _, e := range []float64{1 - 1e-6, 1, 1 + 1e-6} {
		z := must(TaucLorentz(e, 1, 2, 3, 0.5, 1))
		require(t, abs(z.Re-at.Re) < 1e-5, e, z)
	}
	require(t, abs(must(TaucLorentz[float32](1e4, 1, 2, 3, 0.5, 1)).Re-1) < 1e-5, "f32")
	require(t, abs(must(TaucLorentz(1e4, 1, 2, 3, 0.5, 1)).Re-1) < 1e-5, "f64")
	_, e := TaucLorentz(1.0, 1, 2, 1, 2, 1)
	require(t, errorMatches("InvalidInput:c", e), e)
}
