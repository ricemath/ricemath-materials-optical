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

func invariant(ok bool) {
	if !ok {
		panic("invalid fixture")
	}
}

func must[V any](v V, err error) V {
	if err != nil {
		panic(err)
	}
	return v
}

func readTable(name, header string) [][]string {
	table := must(fixture.Read("../tests/fixtures/" + name))
	invariant(strings.Join(table.Columns, "\t") == header)
	return table.Rows
}

func rows[T Float]() [][]string {
	return readTable(fileOf[T](), "function\targs\terror\to\tscale\tk\tx\tmono\tgroup")
}

func exactRows() [][]string {
	r := readTable("exact.tsv", "function\targs\terror\tvalue\tx")
	for _, v := range r {
		invariant(v[4] == "-")
	}
	return r
}

// rowsOf requires complete rows, retaining row and column order.
func rowsOf[T Float, R floatRow[T]](flat []T) []R {
	var probe R
	width := len(probe)
	invariant(len(flat)%width == 0)
	result := make([]R, len(flat)/width)
	for i := range result {
		for j := 0; j < width; j++ {
			result[i][j] = flat[i*width+j]
		}
	}
	return result
}

func index(s string) int {
	n := must(strconv.Atoi(strings.Split(s, ",")[0]))
	invariant(n >= 0)
	return n
}

func unescape(s string) string {
	var b strings.Builder
	for i := 0; i < len(s); i++ {
		c := s[i]
		if c == '\\' {
			i++
			invariant(i < len(s))
			j := strings.IndexByte("ntr\\", s[i])
			invariant(j >= 0)
			c = "\n\t\r\\"[j]
		}
		b.WriteByte(c)
	}
	return b.String()
}

func mapValues[A, B any](a []A, f func(A) B) []B {
	b := make([]B, len(a))
	for i, v := range a {
		b[i] = f(v)
	}
	return b
}

func hex(values []float64) string {
	return strings.Join(mapValues(values, func(v float64) string { return fmt.Sprintf("%016x", math.Float64bits(v)) }), ",")
}
func numbers(s string) []float64      { return must(fixture.Floats(s, ",")) }
func arguments[T Float](s string) []T { return mapValues(numbers(s), fromF64[T]) }

type report struct {
	Rows, ErrorRows, XRows int
	Worst                  float64
}
type replayState struct {
	report
	failures []string
	last     map[string][2]float64
}

func errorMatches(want string, err error) bool {
	if name, ok := strings.CutPrefix(want, "InvalidInput:"); ok {
		var invalid *InvalidInputError
		return errors.As(err, &invalid) && invalid.Name == name
	}
	return errors.Is(err, ErrNoValue)
}

func (s *replayState) expect(ok bool, at string) {
	if !ok {
		s.failures = append(s.failures, at)
	}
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
	tiny := 0x1p-1022
	if is32[T]() {
		tiny = 0x1p-126
	}
	bounds := make([]float64, len(y))
	for i, v := range y {
		yi := float64(v)
		unit := float64(epsilon[T]())*scale[i] + tiny
		bounds[i] = k * unit
		delta := math.Abs(yi - o[i])
		s.Worst = math.Max(s.Worst, delta/unit)
		s.expect(delta <= bounds[i], fmt.Sprintf("%s: route O output %d", r[1], i))
		if x != nil {
			s.expect(math.Abs(yi-x[i]) <= bounds[i]+math.Abs(x[i]-o[i]), r[1]+": route X")
		}
	}
	sign := 1.0
	if r[7] == "down" {
		sign = -1
	}
	if r[7] != "up" && r[7] != "down" {
		return
	}
	if p, ok := s.last[r[8]]; ok {
		s.expect(sign*(p[0]-float64(y[0])) <= 2*math.Max(bounds[0], p[1]), r[1]+": route P")
	}
	s.last[r[8]] = [2]float64{float64(y[0]), bounds[0]}
}

// replayResult supports every flat argument shape and exact text results.
// It collects failures, including wrong error kind/name and absent functions.
func replay[T Float](t interface{ Errorf(string, ...any) }, function string, f func([]T, string) (out[T], error)) report {
	s := replayState{last: make(map[string][2]float64)}
	for _, r := range append(rows[T](), exactRows()...) {
		if r[0] != function {
			continue
		}
		s.Rows++
		var a []T
		if len(r) != 5 {
			a = arguments[T](r[1])
		}
		got, err := f(a, r[1])
		switch {
		case r[2] != "-":
			s.ErrorRows++
			s.expect(errorMatches(r[2], err), fmt.Sprintf("%s: expected %s, got %v", r[1], r[2], err))
		case err != nil:
			s.failures = append(s.failures, fmt.Sprintf("%s: unexpected %v", r[1], err))
		case len(r) == 5:
			s.expect(got.Values == nil && got.Text == r[3], r[1]+": wrong exact result")
		default:
			if r[6] != "-" {
				s.XRows++
			}
			floatChecks(r, got.Values, &s)
		}
	}
	s.expect(s.Rows > 0, "no rows of "+function)
	if len(s.failures) > 0 {
		t.Errorf("failed rows: %s\n%s", function, strings.Join(s.failures, "\n"))
	}
	return s.report
}

type replayFailure string

func (f *replayFailure) Errorf(format string, args ...any) {
	*f = replayFailure(fmt.Sprintf(format, args...))
}

func TestReplayDecoders(t *testing.T) {
	r := rowsOf[float64, [2]float64]([]float64{1, 2, 3, 4})
	require(t, !(len(r) != 2 || r[1][0] != 3 || index("12,a,b") != 12 || unescape(`a\nb\tc\\d\re`) != "a\nb\tc\\d\re" || hex([]float64{1, math.Copysign(0, -1)}) != "3ff0000000000000,8000000000000000" || one(1.0).Values[0] != 1 || three([3]float64{1, 2, 3}).Values[2] != 3 || len(exactRows()) == 0), "decoders")
}

func TestReplayRejectsWrongResults(t *testing.T) {
	for _, factor := range []float64{1 + 1e-6, 1 + 0x1p-40} {
		var failure replayFailure
		replay(&failure, "brendel_bormann", func(a []float64, s string) (out[float64], error) {
			o, e := bbModel(a, s)
			for i := range o.Values {
				o.Values[i] *= factor
			}
			return o, e
		})
		// The 2^-40 perturbation is smaller than this model’s deliberately broad bound.
		require(t, !(factor == 1+1e-6 && !strings.HasPrefix(string(failure), "failed rows")), "missed perturbation")
		t.Logf("factor %.17g: rejected=%t", factor, failure != "")
	}
	var failure replayFailure
	replay(&failure, "absent", bbModel[float64])
	require(t, strings.HasPrefix(string(failure), "failed rows"), "missing function accepted")
}
