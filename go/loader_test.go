package materialsoptical

import (
	"fmt"
	"strings"
	"testing"
)

func TestParseFormulaEntryAndParseTabulatedReplay(t *testing.T) {
	for _, name := range []string{"parse_formula", "parse_tabulated"} {
		r := replay[float64](t, name, func(_ []float64, s string) (out[float64], error) {
			if name == "parse_formula" {
				e, err := ParseFormula[float64](unescape(s))
				return out[float64]{Text: fmt.Sprintf("%d|%d|%s|%s|%s", e.Formula, e.Count, hex(e.RangeUm[:]), hex(e.Coefficients[:]), e.References)}, err
			}
			_, text, _ := strings.Cut(s, ",")
			buf := make([][3]float64, index(s))
			n, e := ParseTabulated(unescape(text), buf)
			flat := make([]float64, 0, 3*n)
			for _, row := range buf[:n] {
				flat = append(flat, row[:]...)
			}
			return out[float64]{Text: fmt.Sprintf("%d|%s", n, hex(flat))}, e
		})
		t.Logf("%s: %+v", name, r)
		want := map[string]report{"parse_formula": {28, 11, 0, 0}, "parse_tabulated": {12, 7, 0, 0}}[name]
		require(t, r == want, r)
	}
}
