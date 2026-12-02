package materialsoptical

import "math"

// Abs is exact; sqrt and FMA are correctly rounded for float64, as in libm.
// The float32 wrappers evaluate in float64 before narrowing (FMA can double
// round). The remaining math algorithms differ from libm; fixture tolerances
// measure agreement, rather than promising identical bits for these wrappers.
func is32[T Float]() bool { return T(1)+T(0x1p-24) == T(1) }

// forType selects the value for the caller's precision without allocation.
func forType[T Float, V any](single, double V) V {
	if is32[T]() {
		return single
	}
	return double
}
func epsilon[T Float]() T          { return fromF64[T](forType[T](0x1p-23, 0x1p-52)) }
func fromF64[T Float](v float64) T { return T(v) }
func isFinite[T Float](x T) bool   { return !math.IsNaN(float64(x)) && !math.IsInf(float64(x), 0) }
func abs[T Float](x T) T           { return T(math.Abs(float64(x))) }
func sqrt[T Float](x T) T          { return T(math.Sqrt(float64(x))) }
func powf[T Float](x, y T) T       { return T(math.Pow(float64(x), float64(y))) }
func exp[T Float](x T) T           { return T(math.Exp(float64(x))) }
func ln[T Float](x T) T            { return T(math.Log(float64(x))) }
func hypot[T Float](x, y T) T      { return T(math.Hypot(float64(x), float64(y))) }
func sin[T Float](x T) T           { return T(math.Sin(float64(x))) }
func cos[T Float](x T) T           { return T(math.Cos(float64(x))) }
func atan2[T Float](x, y T) T      { return T(math.Atan2(float64(x), float64(y))) }
func fma[T Float](x, y, z T) T     { return T(math.FMA(float64(x), float64(y), float64(z))) }

type rule uint8

const (
	positive rule = iota
	nonNegative
	finiteRule
)

func check[T Float](name string, v T, r rule) error {
	reasons := [...]string{"must be finite and greater than 0", "must be finite and not negative", "must be finite"}
	if !isFinite(v) || (r == positive && v <= 0) || (r == nonNegative && v < 0) {
		return &InvalidInputError{Name: name, Reason: reasons[r]}
	}
	return nil
}

type floatRow[T Float] interface{ [2]T | [3]T | [4]T }

func checkRows[T Float, R floatRow[T]](name string, rows []R, rules []rule) error {
	for _, row := range rows {
		for i, r := range rules {
			if err := check(name, row[i], r); err != nil {
				return err
			}
		}
	}
	return nil
}

func finite[T Float](v T) error {
	if !isFinite(v) {
		return &NoValueError{Reason: "the result is not a finite value of the type"}
	}
	return nil
}
