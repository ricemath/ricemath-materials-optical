package materialsoptical

import (
	"strconv"
	"strings"
	"unicode"
	"unicode/utf8"
)

// FormulaEntry holds the first formula 1 through 9 entry in the YAML subset.
// ParseFormula validates its finite f64 numbers and positive increasing um range before conversion to T.
// Malformed entries return InvalidInputError naming text.
type FormulaEntry[T Float] struct {
	// Formula is the refractiveindex.info formula number, 1 through 9.
	Formula uint8
	// RangeUm is the wavelength interval in micrometres, lo < hi.
	RangeUm [2]T
	// Coefficients holds C1 through C17, padded with zeros.
	Coefficients [17]T
	// Count is the number of supplied coefficients.
	Count int
	// References is the first inline REFERENCES value, a substring of the input.
	References string
}

func textError(reason string) error { return &InvalidInputError{Name: "text", Reason: reason} }
func loaderLines(text string) []string {
	lines := strings.Split(text, "\n")
	for i, line := range lines {
		lines[i] = strings.TrimSuffix(line, "\r")
	}
	return lines
}
func loaderItemStart(line string) (string, bool) {
	kind, ok := strings.CutPrefix(strings.TrimSpace(line), "- type: ")
	return strings.TrimSpace(kind), ok
}
func loaderItem(text string, formula bool) (string, []string, error) {
	lines := loaderLines(text)
	start := -1
	for i, line := range lines {
		if strings.TrimRightFunc(line, unicode.IsSpace) == "DATA:" {
			start = i + 1
			break
		}
	}
	if start < 0 {
		return "", nil, textError("missing DATA")
	}
	for i := start; i < len(lines); i++ {
		line := lines[i]
		first, _ := utf8.DecodeRuneInString(line)
		if line != "" && !unicode.IsSpace(first) && !strings.HasPrefix(line, "-") {
			break
		}
		kind, ok := loaderItemStart(line)
		if !ok || !(formula && strings.HasPrefix(kind, "formula ") || !formula && (kind == "tabulated n" || kind == "tabulated nk")) {
			continue
		}
		end := i + 1
		for ; end < len(lines); end++ {
			line = lines[end]
			first, _ = utf8.DecodeRuneInString(line)
			_, next := loaderItemStart(line)
			if next || line != "" && !unicode.IsSpace(first) && !strings.HasPrefix(line, "-") {
				break
			}
		}
		return kind, lines[i+1 : end], nil
	}
	return "", nil, textError("missing matching item")
}
func loaderKey(body []string, name string) (string, error) {
	for _, line := range body {
		if value, ok := strings.CutPrefix(strings.TrimSpace(line), name); ok {
			return value, nil
		}
	}
	return "", textError("missing key")
}
func loaderNumbers(text string, out []float64) (int, error) {
	words := strings.Fields(text)
	for i, word := range words {
		if i >= len(out) {
			return 0, textError("too many numbers")
		}
		// Rust's decimal parser does not accept Go hexadecimal floats or separators.
		if strings.ContainsAny(word, "_xXpP") {
			return 0, textError("bad number")
		}
		v, e := strconv.ParseFloat(word, 64)
		if e != nil && !isFinite(v) {
			if n, ok := e.(*strconv.NumError); !ok || n.Err != strconv.ErrRange {
				return 0, textError("bad number")
			}
		} else if e != nil {
			return 0, textError("bad number")
		}
		if e = check("text", v, finiteRule); e != nil {
			return 0, e
		}
		out[i] = v
	}
	return len(words), nil
}
func loaderReferences(text string) string {
	for _, line := range loaderLines(text) {
		if value, ok := strings.CutPrefix(line, "REFERENCES:"); ok {
			value = strings.TrimSpace(value)
			if strings.HasPrefix(value, "|") || strings.HasPrefix(value, ">") {
				return ""
			}
			if len(value) >= 2 && strings.HasPrefix(value, "\"") && strings.HasSuffix(value, "\"") {
				return value[1 : len(value)-1]
			}
			return value
		}
	}
	return ""
}

// ParseFormula reads the first formula 1 through 9 entry, a wavelength range in um and 1 to 17 coefficients.
// Numbers are finite f64 values converted to T; unused coefficients are zero.
// InvalidInputError names text for malformed or missing fields.
func ParseFormula[T Float](text string) (FormulaEntry[T], error) {
	var entry FormulaEntry[T]
	kind, body, e := loaderItem(text, true)
	if e != nil {
		return entry, e
	}
	number := strings.TrimSpace(strings.TrimPrefix(kind, "formula "))
	if len(number) != 1 || number[0] < '1' || number[0] > '9' {
		return entry, textError("bad formula number")
	}
	value, e := loaderKey(body, "wavelength_range:")
	if e != nil {
		return entry, e
	}
	var limits [2]float64
	n, e := loaderNumbers(value, limits[:])
	if e != nil {
		return entry, e
	}
	if n != 2 || limits[0] <= 0 || limits[1] <= limits[0] {
		return entry, textError("bad wavelength range")
	}
	value, e = loaderKey(body, "coefficients:")
	if e != nil {
		return entry, e
	}
	var coefficients [17]float64
	n, e = loaderNumbers(value, coefficients[:])
	if e != nil {
		return entry, e
	}
	if n == 0 {
		return entry, textError("no coefficients")
	}
	entry.Formula = number[0] - '0'
	entry.Count = n
	entry.References = loaderReferences(text)
	for i, v := range limits {
		entry.RangeUm[i] = fromF64[T](v)
	}
	for i, v := range coefficients {
		entry.Coefficients[i] = fromF64[T](v)
	}
	return entry, nil
}
func loaderIndent(line string) int {
	n := 0
	for _, r := range line {
		if !unicode.IsSpace(r) {
			break
		}
		n++
	}
	return n
}
func loaderTableRows(body []string) ([]string, error) {
	for i, line := range body {
		if !strings.HasPrefix(strings.TrimSpace(line), "data:") {
			continue
		}
		indent, end := loaderIndent(line), i+1
		for ; end < len(body); end++ {
			if strings.TrimSpace(body[end]) == "" || loaderIndent(body[end]) <= indent {
				break
			}
		}
		return body[i+1 : end], nil
	}
	return nil, textError("missing data")
}
func loaderTableRow(line string, nk bool) ([3]float64, error) {
	var row [3]float64
	n, e := loaderNumbers(line, row[:])
	if e != nil {
		return row, e
	}
	want := 2
	if nk {
		want = 3
	}
	if n != want {
		return row, textError("wrong column count")
	}
	return row, nil
}

// ParseTabulated reads the first tabulated n or nk entry into [wavelength,n,k] rows, wavelength in um.
// Finite f64 values convert to T; n tables get k=0. Wavelengths must strictly increase.
// InvalidInputError names text for malformed input or out for insufficient capacity; validation precedes writes.
func ParseTabulated[T Float](text string, out [][3]T) (int, error) {
	kind, body, e := loaderItem(text, false)
	if e != nil {
		return 0, e
	}
	rows, e := loaderTableRows(body)
	if e != nil {
		return 0, e
	}
	var previous float64
	for i, line := range rows {
		row, err := loaderTableRow(line, kind == "tabulated nk")
		if err != nil {
			return 0, err
		}
		if i > 0 && row[0] <= previous {
			return 0, textError("wavelengths must increase")
		}
		previous = row[0]
	}
	if len(rows) == 0 {
		return 0, textError("no rows")
	}
	if len(out) < len(rows) {
		return 0, &InvalidInputError{Name: "out", Reason: "buffer too short"}
	}
	for i, line := range rows {
		row, err := loaderTableRow(line, kind == "tabulated nk")
		if err != nil {
			return 0, err
		}
		for j, v := range row {
			out[i][j] = fromF64[T](v)
		}
	}
	return len(rows), nil
}
