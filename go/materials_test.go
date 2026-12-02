package materialsoptical

import (
	"fmt"
	"math"
	"strings"
	"testing"
)

func materialExact[T Float](function string, s string) out[T] {
	if function == "material" {
		if m := NewMaterial(index(s)); m != nil {
			return out[T]{Text: fmt.Sprintf("%s|%d|%s|%s|%s", m.Name, m.Formula, hex(m.Coefficients), hex(m.RangeUm[:]), m.References)}
		}
	} else if m := Find(unescape(s)); m != nil {
		for i, record := range materials {
			if record.Name == m.Name {
				return out[T]{Text: fmt.Sprint(i)}
			}
		}
	}
	return out[T]{Text: "none"}
}

func replayMaterials[T Float](t *testing.T) {
	materialProperties[T](t)
	replayFunction(t, "material", report{Rows: 14}, func(_ []T, s string) (out[T], error) { return materialExact[T]("material", s), nil })
	replayFunction(t, "find", report{Rows: 18}, func(_ []T, s string) (out[T], error) { return materialExact[T]("find", s), nil })
	want := forType[T](report{Rows: 105, ErrorRows: 33, XRows: 72}, report{Rows: 105, ErrorRows: 27, XRows: 78})
	replayFunction(t, "refractive_index", want, func(a []T, s string) (out[T], error) {
		v, e := RefractiveIndex(NewMaterial(index(s)), a[1])
		return one(v), e
	})
}

// Given generated records and indices, when replayed, then exact records and O/X/P bounds hold.
func TestMaterialReplays(t *testing.T) { replayMaterials[float64](t); replayMaterials[float32](t) }

// Given all records, when looked up, then names are exact and invalid indices return nil.
func TestNewMaterialLookupRoundTrips(t *testing.T) {
	for i := 0; i < 13; i++ {
		m := NewMaterial(i)
		require(t, m != nil, i)
		require(t, Find(m.Name) != nil && Find(m.Name).Name == m.Name, i)
		checkEach(t, []string{strings.ToUpper(m.Name), " " + m.Name, m.Name + " "}, func(s string) bool { return Find(s) == nil })
		for j := 0; j < i; j++ {
			require(t, NewMaterial(j).Name != m.Name, m.Name)
		}
	}
	checkEach(t, []int{-1, 13, math.MaxInt}, func(i int) bool { return NewMaterial(i) == nil })
	require(t, Find("") == nil)
}

// Given each material, when evaluating interior points and range endpoints,
// then solids disperse normally and acceptance uses the original f64 endpoints.
func materialProperties[T Float](t *testing.T) {
	for i := 0; i < 13; i++ {
		m := NewMaterial(i)
		lo, hi := m.RangeUm[0], m.RangeUm[1]
		for _, v := range []T{T(lo), T(hi), T(lo - forType[T](0x1p-22, 0x1p-52)*lo), T(hi + forType[T](0x1p-22, 0x1p-52)*hi), T(math.NaN()), T(math.Inf(1)), T(math.Inf(-1)), 0, -1} {
			_, e := RefractiveIndex(m, v)
			inside := lo <= float64(v) && float64(v) <= hi
			require(t, (e == nil) == inside && (inside || errorMatches("InvalidInput:lambda_um", e)), m.Name, v, e)
		}
		if strings.HasPrefix(m.Name, "air_") {
			continue
		}
		previous := T(math.MaxFloat32)
		for step := 1; step < 10; step++ {
			lambda := T(lo + (hi-lo)*float64(step)/10)
			n, e := RefractiveIndex(m, lambda)
			require(t, e == nil && n > 1 && n < previous, m.Name, lambda, n, e)
			previous = n
		}
	}
}

func TestMaterialProperties(t *testing.T) {
	materialProperties[float64](t)
	materialProperties[float32](t)
}

func TestRefractiveIndexValidationAndModelErrors(t *testing.T) {
	for _, c := range []struct {
		formula      uint8
		coefficients []float64
		lambda       float64
		error        string
	}{
		{1, make([]float64, 18), math.NaN(), "InvalidInput:lambda_um"},
		{1, make([]float64, 18), 3, "InvalidInput:lambda_um"},
		{1, make([]float64, 18), 1, "InvalidInput:coefficients"},
		{0, nil, 1, "InvalidInput:formula"},
		{1, []float64{0, 1, 1}, 1, "NoValue"},
		{1, []float64{math.NaN()}, 1, "InvalidInput:a"},
	} {
		m := Material{Formula: c.formula, RangeUm: [2]float64{0, 2}, Coefficients: c.coefficients}
		_, e := RefractiveIndex(&m, c.lambda)
		require(t, errorMatches(c.error, e), c, e)
	}
}
