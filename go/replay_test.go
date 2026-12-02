package materialsoptical

import (
	"errors"
	"fmt"
	"math"
	"strconv"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-materials-optical-rust/go/internal/fixture"
)

type out[T Float] struct {
	Values []T
	Text   string
}

func one[T Float](v T) out[T]           { return out[T]{Values: []T{v}} }
func three[T Float](v [3]T) out[T]      { return out[T]{Values: v[:]} }
func pair[T Float](z Complex[T]) out[T] { return out[T]{Values: []T{z.Re, z.Im}} }
func fileOf[T Float]() string {
	if is32[T]() {
		return "values_f32.tsv"
	}
	return "values.tsv"
}

func readTable(name, header string) [][]string {
	table, err := fixture.Read("../tests/fixtures/" + name)
	if err != nil {
		panic(err)
	}
	if strings.Join(table.Columns, "\t") != header {
		panic("bad column line: " + name)
	}
	return table.Rows
}

func rows[T Float]() [][]string {
	return readTable(fileOf[T](), "function\targs\terror\to\tscale\tk\tx\tmono\tgroup")
}

func exactRows() [][]string {
	r := readTable("exact.tsv", "function\targs\terror\tvalue\tx")
	for _, v := range r {
		if v[4] != "-" {
			panic("exact.tsv: route X is not used")
		}
	}
	return r
}

// rowsOf requires complete rows, retaining row and column order.
func rowsOf[T Float, R floatRow[T]](flat []T) []R {
	var probe R
	width := len(probe)
	if len(flat)%width != 0 {
		panic("incomplete fixture row")
	}
	result := make([]R, len(flat)/width)
	for i := range result {
		for j := 0; j < width; j++ {
			result[i][j] = flat[i*width+j]
		}
	}
	return result
}

func index(s string) int {
	n, err := strconv.Atoi(strings.Split(s, ",")[0])
	if err != nil || n < 0 {
		panic("not an index: " + s)
	}
	return n
}

func unescape(s string) string {
	var b strings.Builder
	for i := 0; i < len(s); i++ {
		if s[i] != '\\' {
			b.WriteByte(s[i])
			continue
		}
		i++
		if i == len(s) {
			panic("bad escape")
		}
		switch s[i] {
		case 'n':
			b.WriteByte('\n')
		case 't':
			b.WriteByte('\t')
		case 'r':
			b.WriteByte('\r')
		case '\\':
			b.WriteByte('\\')
		default:
			panic("bad escape")
		}
	}
	return b.String()
}

func hex(values []float64) string {
	s := make([]string, len(values))
	for i, v := range values {
		s[i] = fmt.Sprintf("%016x", math.Float64bits(v))
	}
	return strings.Join(s, ",")
}

func numbers(s string) []float64 {
	v, err := fixture.Floats(s, ",")
	if err != nil {
		panic(err)
	}
	return v
}

type (
	report struct {
		Rows, ErrorRows, XRows int
		Worst                  float64
	}
	replayState struct {
		report
		failures []string
		last     map[string][2]float64
	}
)

func errorMatches(want string, err error) bool {
	if name, ok := strings.CutPrefix(want, "InvalidInput:"); ok {
		var invalid *InvalidInputError
		return errors.As(err, &invalid) && invalid.Name == name
	}
	return errors.Is(err, ErrNoValue)
}

// floatChecks preserves O: k*(eps*scale+tiny), X: bound+|x-o|, and
// P: sign*(previous-current)<=2*max(bounds), grouped in fixture order.
func floatChecks[T Float](r []string, y []T, s *replayState) {
	o, scale, x := numbers(r[3]), numbers(r[4]), numbers(r[6])
	k := numbers(r[5])[0]
	if len(y) != len(o) {
		s.failures = append(s.failures, "wrong output count")
		return
	}
	tiny := math.Float64frombits(0x0010000000000000)
	if is32[T]() {
		tiny = float64(math.Float32frombits(0x00800000))
	}
	bounds := make([]float64, len(y))
	if x != nil {
		s.XRows++
	}
	for i, v := range y {
		yi := float64(v)
		unit := float64(epsilon[T]())*scale[i] + tiny
		bounds[i] = k * unit
		delta := math.Abs(yi - o[i])
		s.Worst = math.Max(s.Worst, delta/unit)
		if !(delta <= bounds[i]) {
			s.failures = append(s.failures, fmt.Sprintf("%s: route O output %d: got %e oracle %e bound %e", r[1], i, yi, o[i], bounds[i]))
		}
		if x != nil && !(math.Abs(yi-x[i]) <= bounds[i]+math.Abs(x[i]-o[i])) {
			s.failures = append(s.failures, r[1]+": route X")
		}
	}
	sign := 1.0
	if r[7] == "down" {
		sign = -1
	} else if r[7] != "up" {
		return
	}
	if p, ok := s.last[r[8]]; ok && !(sign*(p[0]-float64(y[0])) <= 2*math.Max(bounds[0], p[1])) {
		s.failures = append(s.failures, r[1]+": route P")
	}
	s.last[r[8]] = [2]float64{float64(y[0]), bounds[0]}
}

// replayResult supports every flat argument shape and exact text results.
// It collects failures, including wrong error kind/name and absent functions.
func replayResult[T Float](function string, f func([]T, string) (out[T], error)) (report, string) {
	s := replayState{last: make(map[string][2]float64)}
	all := rows[T]()
	file := fileOf[T]()
	found := false
	for _, r := range all {
		found = found || r[0] == function
	}
	if !found {
		all = exactRows()
		file = "exact.tsv"
	}
	for _, r := range all {
		if r[0] != function {
			continue
		}
		s.Rows++
		var a []T
		if file != "exact.tsv" {
			values := numbers(r[1])
			a = make([]T, len(values))
			for i, v := range values {
				a[i] = fromF64[T](v)
			}
		}
		got, err := f(a, r[1])
		switch {
		case r[2] != "-":
			s.ErrorRows++
			if !errorMatches(r[2], err) {
				s.failures = append(s.failures, fmt.Sprintf("%s: expected %s, got %v", r[1], r[2], err))
			}
		case err != nil:
			s.failures = append(s.failures, fmt.Sprintf("%s: unexpected %v", r[1], err))
		case file == "exact.tsv":
			if got.Values != nil || got.Text != r[3] {
				s.failures = append(s.failures, r[1]+": wrong exact result")
			}
		default:
			floatChecks(r, got.Values, &s)
		}
	}
	if s.Rows == 0 {
		s.failures = append(s.failures, "no rows of "+function)
	}
	if len(s.failures) > 0 {
		return s.report, "failed rows: " + file + " " + function + "\n" + strings.Join(s.failures, "\n")
	}
	return s.report, ""
}

func replay[T Float](t *testing.T, function string, f func([]T, string) (out[T], error)) report {
	t.Helper()
	r, failure := replayResult(function, f)
	if failure != "" {
		t.Errorf("%s", failure)
	}
	return r
}

func TestReplayDecoders(t *testing.T) {
	r := rowsOf[float64, [2]float64]([]float64{1, 2, 3, 4})
	require(t, !(len(r) != 2 || r[1][0] != 3 || index("12,a,b") != 12 || unescape(`a\nb\tc\\d\re`) != "a\nb\tc\\d\re" || hex([]float64{1, math.Copysign(0, -1)}) != "3ff0000000000000,8000000000000000" || one(1.0).Values[0] != 1 || three([3]float64{1, 2, 3}).Values[2] != 3 || len(exactRows()) == 0), "decoders")
}

func TestReplayRejectsWrongResults(t *testing.T) {
	for _, factor := range []float64{1 + 1e-6, 1 + 0x1p-40} {
		_, failure := replayResult("brendel_bormann", func(a []float64, s string) (out[float64], error) {
			o, e := bbModel(a, s)
			for i := range o.Values {
				o.Values[i] *= factor
			}
			return o, e
		})
		// The 2^-40 perturbation is smaller than this model’s deliberately broad bound.
		require(t, !(factor == 1+1e-6 && !strings.HasPrefix(failure, "failed rows")), "missed perturbation")
		t.Logf("factor %.17g: rejected=%t", factor, failure != "")
	}
	_, failure := replayResult("absent", bbModel[float64])
	require(t, !(!strings.HasPrefix(failure, "failed rows")), "missing function accepted")
}

func TestReplayRejectsErrorKindNameAndNonfinite(t *testing.T) {
	for _, change := range []func(out[float64], error) (out[float64], error){
		func(o out[float64], e error) (out[float64], error) {
			if e != nil {
				e = &InvalidInputError{Name: "wrong"}
			}
			return o, e
		},
		func(o out[float64], e error) (out[float64], error) {
			if e != nil {
				e = &NoValueError{}
			}
			return o, e
		},
		func(o out[float64], e error) (out[float64], error) {
			if e == nil {
				o.Values[0] = math.NaN()
			}
			return o, e
		},
		func(o out[float64], e error) (out[float64], error) {
			if e == nil {
				o.Values = nil
			}
			return o, e
		},
	} {
		_, failure := replayResult("brendel_bormann", func(a []float64, s string) (out[float64], error) { o, e := bbModel(a, s); return change(o, e) })
		require(t, strings.HasPrefix(failure, "failed rows"), failure)
	}
}
