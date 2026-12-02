package materialsoptical

import (
	"errors"
	"slices"
	"strconv"
	"strings"
	"unicode"
)

// FormulaEntry holds formula 1–9, its um range, zero-padded C1–C17 and inline references.
// ParseFormula reports malformed fields as InvalidInputError naming text.
type FormulaEntry[T Float] struct {
	Formula      uint8  // Formula number, 1 through 9.
	RangeUm      [2]T   // Positive increasing wavelength interval in micrometres.
	Coefficients [17]T  // C1 through C17, padded with zeros.
	Count        int    // Supplied coefficient count.
	References   string // First inline REFERENCES value, borrowed from the input.
}

// loader keeps the first error while parsing independent fields in signature order.
type loader struct{ err error }

func (p *loader) reject(bad bool, reason string) {
	if bad && p.err == nil {
		p.err = &InvalidInputError{Name: "text", Reason: reason}
	}
}

func loaderLines(text string) []string {
	lines := strings.Split(text, "\n")
	for i, s := range lines {
		lines[i] = strings.TrimSuffix(s, "\r")
	}
	return lines
}

func loaderIndent(s string) int {
	return len([]rune(s)) - len([]rune(strings.TrimLeftFunc(s, unicode.IsSpace)))
}

func loaderStart(s string) (string, bool) {
	v, ok := strings.CutPrefix(strings.TrimSpace(s), "- type: ")
	return strings.TrimSpace(v), ok
}

func loaderUntil(lines []string, stop func(string) bool) []string {
	if i := slices.IndexFunc(lines, stop); i >= 0 {
		return lines[:i]
	}
	return lines
}

func (p *loader) item(text string, formula bool) (string, []string) {
	lines := loaderLines(text)
	start := slices.IndexFunc(lines, func(s string) bool { return strings.TrimRightFunc(s, unicode.IsSpace) == "DATA:" })
	p.reject(start < 0, "missing DATA")
	if p.err != nil {
		return "", nil
	}
	body := loaderUntil(lines[start+1:], func(s string) bool { return s != "" && loaderIndent(s) == 0 && !strings.HasPrefix(s, "-") })
	for i, s := range body {
		kind, ok := loaderStart(s)
		if ok && (formula && strings.HasPrefix(kind, "formula ") || !formula && (kind == "tabulated n" || kind == "tabulated nk")) {
			return kind, loaderUntil(body[i+1:], func(s string) bool { _, next := loaderStart(s); return next })
		}
	}
	p.reject(true, "missing matching item")
	return "", nil
}

func (p *loader) key(body []string, name string) string {
	for _, s := range body {
		if v, ok := strings.CutPrefix(strings.TrimSpace(s), name); ok {
			return v
		}
	}
	p.reject(true, "missing key")
	return ""
}

func (p *loader) numbers(text string, out []float64) int {
	words := strings.Fields(text)
	for i, word := range words {
		p.reject(i >= len(out), "too many numbers")
		p.reject(strings.ContainsAny(word, "_xXpP"), "bad number")
		if p.err != nil {
			return 0
		}
		v, e := strconv.ParseFloat(word, 64)
		p.reject(e != nil && !errors.Is(e, strconv.ErrRange), "bad number")
		if p.err == nil {
			p.err = check("text", v, finiteRule)
		}
		if p.err != nil {
			return 0
		}
		out[i] = v
	}
	return len(words)
}

func loaderReferences(text string) string {
	for _, s := range loaderLines(text) {
		if v, ok := strings.CutPrefix(s, "REFERENCES:"); ok {
			v = strings.TrimSpace(v)
			if strings.HasPrefix(v, "|") || strings.HasPrefix(v, ">") {
				return ""
			}
			if len(v) >= 2 && v[0] == '"' && v[len(v)-1] == '"' {
				return v[1 : len(v)-1]
			}
			return v
		}
	}
	return ""
}

// ParseFormula reads formula 1–9, a positive increasing um range and 1–17 finite f64 coefficients converted to T.
// Malformed or missing fields return InvalidInputError naming text; unused coefficients are zero.
func ParseFormula[T Float](text string) (FormulaEntry[T], error) {
	var p loader
	var entry FormulaEntry[T]
	kind, body := p.item(text, true)
	number := strings.TrimSpace(strings.TrimPrefix(kind, "formula "))
	p.reject(len(number) != 1 || number[0] < '1' || number[0] > '9', "bad formula number")
	var limits [2]float64
	n := p.numbers(p.key(body, "wavelength_range:"), limits[:])
	p.reject(n != 2 || limits[0] <= 0 || limits[1] <= limits[0], "bad wavelength range")
	var c [17]float64
	n = p.numbers(p.key(body, "coefficients:"), c[:])
	p.reject(n == 0, "no coefficients")
	if p.err != nil {
		return entry, p.err
	}
	entry.Formula, entry.Count, entry.References = number[0]-'0', n, loaderReferences(text)
	for i, v := range limits {
		entry.RangeUm[i] = fromF64[T](v)
	}
	for i, v := range c {
		entry.Coefficients[i] = fromF64[T](v)
	}
	return entry, nil
}

// ParseTabulated reads [wavelength,n,k] rows in um; n tables get k=0. Finite f64 numbers convert to T.
// InvalidInputError names text for malformed rows or nonincreasing wavelengths, or out for insufficient capacity.
// All text validation precedes writes and capacity checks.
func ParseTabulated[T Float](text string, out [][3]T) (int, error) {
	var p loader
	kind, body := p.item(text, false)
	start := slices.IndexFunc(body, func(s string) bool { return strings.HasPrefix(strings.TrimSpace(s), "data:") })
	p.reject(start < 0, "missing data")
	if p.err != nil {
		return 0, p.err
	}
	rows := make([][3]float64, 0, len(body)-start-1)
	columns := 2
	if kind == "tabulated nk" {
		columns = 3
	}
	for _, s := range body[start+1:] {
		if strings.TrimSpace(s) == "" || loaderIndent(s) <= loaderIndent(body[start]) {
			break
		}
		var row [3]float64
		p.reject(p.numbers(s, row[:]) != columns, "wrong column count")
		p.reject(len(rows) > 0 && row[0] <= rows[len(rows)-1][0], "wavelengths must increase")
		if p.err != nil {
			return 0, p.err
		}
		rows = append(rows, row)
	}
	p.reject(len(rows) == 0, "no rows")
	if p.err != nil {
		return 0, p.err
	}
	if len(out) < len(rows) {
		return 0, &InvalidInputError{Name: "out", Reason: "buffer too short"}
	}
	for i, row := range rows {
		for j, v := range row {
			out[i][j] = fromF64[T](v)
		}
	}
	return len(rows), nil
}
