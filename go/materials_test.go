package materialsoptical

import (
	"fmt"
	"math"
	"strings"
	"testing"
)

func materialRow[T Float](s string) out[T] {
	m := NewMaterial(index(s))
	text := "none"
	if m != nil {
		text = fmt.Sprintf("%s|%d|%s|%s|%s", m.Name, m.Formula, hex(m.Coefficients), hex(m.RangeUm[:]), m.References)
	}
	return out[T]{Text: text}
}

func findRow[T Float](s string) out[T] {
	text := "none"
	if m := Find(unescape(s)); m != nil {
		for i := 0; i < 13; i++ {
			if NewMaterial(i).Name == m.Name {
				text = fmt.Sprint(i)
			}
		}
	}
	return out[T]{Text: text}
}

func refractiveIndexRow[T Float](a []T, s string) (out[T], error) {
	v, e := RefractiveIndex(NewMaterial(index(s)), a[1])
	return one(v), e
}

func materialReplays[T Float](t *testing.T) {
	replayFunction(t, "material", report{Rows: 14}, func(_ []T, s string) (out[T], error) { return materialRow[T](s), nil })
	replayFunction(t, "find", report{Rows: 18}, func(_ []T, s string) (out[T], error) { return findRow[T](s), nil })
	want := forType[T](report{Rows: 105, ErrorRows: 33, XRows: 72}, report{Rows: 105, ErrorRows: 27, XRows: 78})
	replayFunction(t, "refractive_index", want, refractiveIndexRow[T])
}

// Given generated records and indices, when replayed, then exact records and O/X/P bounds hold.
func TestMaterialFindRefractiveIndexReplays(t *testing.T) {
	materialReplays[float64](t)
	materialReplays[float32](t)
}

// Given all records, when looked up, then names are exact and invalid indices return nil.
func TestNewMaterialLookupRoundTrips(t *testing.T) {
	for i := 0; i < 13; i++ {
		m := NewMaterial(i)
		require(t, m != nil, i)
		require(t, Find(m.Name) != nil && Find(m.Name).Name == m.Name, i)
		for _, s := range []string{strings.ToUpper(m.Name), " " + m.Name, m.Name + " "} {
			require(t, Find(s) == nil, s)
		}
		for j := 0; j < i; j++ {
			require(t, NewMaterial(j).Name != m.Name, m.Name)
		}
	}
	for _, i := range []int{-1, 13, math.MaxInt} {
		require(t, NewMaterial(i) == nil, i)
	}
	require(t, Find("") == nil)
}

func materialDispersion[T Float](t *testing.T) {
	for i := 0; i < 13; i++ {
		m := NewMaterial(i)
		if strings.HasPrefix(m.Name, "air_") {
			continue
		}
		previous := T(math.MaxFloat32)
		for step := 1; step < 10; step++ {
			lambda := T(m.RangeUm[0] + (m.RangeUm[1]-m.RangeUm[0])*float64(step)/10)
			n, e := RefractiveIndex(m, lambda)
			require(t, e == nil && n > 1 && n < previous, m.Name, lambda, n, e)
			previous = n
		}
	}
}

func TestMaterialSolidsHaveNormalDispersion(t *testing.T) {
	materialDispersion[float64](t)
	materialDispersion[float32](t)
}

// Given inclusive f64 endpoints, when narrowed, then the original range still controls acceptance.
func TestRefractiveIndexRangeChecksUseOriginalEndpoints(t *testing.T) {
	for i := 0; i < 13; i++ {
		m := NewMaterial(i)
		lo, hi := m.RangeUm[0], m.RangeUm[1]
		for _, v := range []float64{lo, hi} {
			_, e := RefractiveIndex(m, v)
			require(t, e == nil, m.Name, v, e)
		}
		for _, v := range []float64{lo - 0x1p-52*lo, hi + 0x1p-52*hi, math.NaN(), math.Inf(1), math.Inf(-1), 0, -1} {
			_, e := RefractiveIndex(m, v)
			require(t, errorMatches("InvalidInput:lambda_um", e), m.Name, v, e)
		}
		for _, v := range []float32{float32(lo), float32(hi)} {
			_, e := RefractiveIndex(m, v)
			inside := lo <= float64(v) && float64(v) <= hi
			require(t, (e == nil) == inside, m.Name, v, e)
		}
	}
}

func TestRefractiveIndexValidationAndModelErrors(t *testing.T) {
	m := Material{Formula: 1, RangeUm: [2]float64{0, 2}, Coefficients: make([]float64, 18)}
	_, e := RefractiveIndex(&m, math.NaN())
	require(t, errorMatches("InvalidInput:lambda_um", e), e)
	_, e = RefractiveIndex(&m, 3.0)
	require(t, errorMatches("InvalidInput:lambda_um", e), e)
	_, e = RefractiveIndex(&m, 1.0)
	require(t, errorMatches("InvalidInput:coefficients", e), e)
	m.Coefficients = nil
	m.Formula = 0
	_, e = RefractiveIndex(&m, 1.0)
	require(t, errorMatches("InvalidInput:formula", e), e)
	m.Formula = 1
	m.Coefficients = []float64{0, 1, 1}
	_, e = RefractiveIndex(&m, 1.0)
	require(t, errorMatches("NoValue", e), e)
	m.Coefficients = []float64{math.NaN()}
	_, e = RefractiveIndex(&m, 1.0)
	require(t, errorMatches("InvalidInput:a", e), e)
}
