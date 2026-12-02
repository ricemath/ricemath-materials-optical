package materialsoptical

import (
	"fmt"
	"math"
	"strings"
	"testing"
)

func TestParseFormulaReplay(t *testing.T) {
	r := replay[float64](t, "parse_formula", func(_ []float64, s string) (out[float64], error) {
		e, err := ParseFormula[float64](unescape(s))
		return out[float64]{Text: fmt.Sprintf("%d|%d|%s|%s|%s", e.Formula, e.Count, hex(e.RangeUm[:]), hex(e.Coefficients[:]), e.References)}, err
	})
	t.Logf("ParseFormula: %+v", r)
	require(t, r.Rows == 28 && r.ErrorRows == 11 && r.XRows == 0, r)
}

func TestParseTabulatedReplay(t *testing.T) {
	r := replay[float64](t, "parse_tabulated", func(_ []float64, s string) (out[float64], error) {
		_, text, _ := strings.Cut(s, ",")
		buf := make([][3]float64, index(s))
		n, e := ParseTabulated(unescape(text), buf)
		flat := make([]float64, 0, 3*n)
		for _, v := range buf[:n] {
			flat = append(flat, v[:]...)
		}
		return out[float64]{Text: fmt.Sprintf("%d|%s", n, hex(flat))}, e
	})
	t.Logf("ParseTabulated: %+v", r)
	require(t, r.Rows == 12 && r.ErrorRows == 7 && r.XRows == 0, r)
}

func TestFormulaEntryRoundingCRLFAndReferences(t *testing.T) {
	for _, r := range exactRows() {
		if r[0] != "parse_formula" || r[2] != "-" {
			continue
		}
		text := unescape(r[1])
		e := must(ParseFormula[float64](text))
		single := must(ParseFormula[float32](text))
		require(t, single.Formula == e.Formula && single.Count == e.Count && single.References == e.References, r)
		for i, v := range single.RangeUm {
			require(t, math.Float32bits(v) == math.Float32bits(float32(e.RangeUm[i])), r)
		}
		for i, v := range single.Coefficients {
			require(t, math.Float32bits(v) == math.Float32bits(float32(e.Coefficients[i])), r)
		}
		crlf := strings.ReplaceAll(strings.ReplaceAll(text, "\r\n", "\n"), "\n", "\r\n")
		require(t, must(ParseFormula[float64](crlf)) == e, r)
		require(t, e.References == "" || strings.Contains(text, e.References), r)
	}
}

func TestParseTabulatedExactCapacityAndTextBeforeOut(t *testing.T) {
	for _, r := range exactRows() {
		if r[0] != "parse_tabulated" || r[2] != "-" {
			continue
		}
		_, escaped, _ := strings.Cut(r[1], ",")
		text := unescape(escaped)
		buf := make([][3]float64, index(r[1]))
		n := must(ParseTabulated(text, buf))
		require(t, must(ParseTabulated(text, buf[:n])) == n, r)
		_, e := ParseTabulated(text, buf[:n-1])
		require(t, errorMatches("InvalidInput:out", e), r, e)
		single := make([][3]float32, n)
		require(t, must(ParseTabulated(text, single)) == n, r)
		for i, row := range single {
			for j, v := range row {
				require(t, math.Float32bits(v) == math.Float32bits(float32(buf[i][j])), r)
			}
		}
		other := make([][3]float64, len(buf))
		require(t, must(ParseTabulated(strings.ReplaceAll(text, "\n", "\r\n"), other)) == n, r)
		require(t, hex(flattenTable(other)) == hex(flattenTable(buf)), r)
	}
	buf := [][3]float64{{9, 9, 9}}
	_, e := ParseTabulated("DATA:\n- type: tabulated nk\n  data: |\n    1 2 3\n    2 NaN 0\n", buf)
	require(t, errorMatches("InvalidInput:text", e) && buf[0] == [3]float64{9, 9, 9}, buf, e)
}

func flattenTable(rows [][3]float64) []float64 {
	flat := make([]float64, 0, len(rows)*3)
	for _, row := range rows {
		flat = append(flat, row[:]...)
	}
	return flat
}

func TestParseFormulaAndParseTabulatedGrammar(t *testing.T) {
	text := "REFERENCES: \"test reference\"\nREFERENCES: ignored\nDATA:  \n- type: tabulated k\n  data: |\n    1 9\n- type: formula 5\n  wavelength_range: 1 2\n  wavelength_range: bad\n  coefficients: -0 3\n  coefficients: bad\n- type: formula 1\n  coefficients: bad\n"
	e := must(ParseFormula[float64](text))
	require(t, e.Formula == 5 && e.Count == 2 && e.References == "test reference" && math.Signbit(e.Coefficients[0]), e)
	table := "DATA:\n- type: tabulated n\n  data: |\n    -1 -2\n    0 3\n  ignored: value\n- type: tabulated nk\n  data: |\n    bad\n"
	buf := [][3]float64{{9, 9, 9}, {9, 9, 9}, {9, 9, 9}}
	require(t, must(ParseTabulated(table, buf)) == 2 && buf[0] == [3]float64{-1, -2, 0} && buf[1] == [3]float64{0, 3, 0} && buf[2] == [3]float64{9, 9, 9}, buf)
	for _, reference := range []string{"|", "> folded"} {
		text = "REFERENCES: " + reference + "\nDATA:\n- type: formula 1\n  wavelength_range: 1 2\n  coefficients: 3\n"
		require(t, must(ParseFormula[float64](text)).References == "", text)
	}
	for _, bad := range []string{
		"DATA:\nNEXT:\n- type: formula 1\n  wavelength_range: 1 2\n  coefficients: 3\n",
		" DATA:\n- type: formula 1\n  wavelength_range: 1 2\n  coefficients: 3\n",
		"DATA:\n- type: formula 01\n  wavelength_range: 1 2\n  coefficients: 3\n",
		"DATA:\n- type: formula 1\n  wavelength_range: 1 2\n- type: formula 2\n  coefficients: 3\n",
	} {
		_, err := ParseFormula[float64](bad)
		require(t, errorMatches("InvalidInput:text", err), bad, err)
	}
}
