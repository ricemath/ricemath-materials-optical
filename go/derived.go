package materialsoptical

import "math"

// GroupIndex returns n-lambda*dnDlambda, with lambda in um and dnDlambda in 1/um. InvalidInputError names lambda/n (positive) or dn_dlambda (finite); NoValueError reports a nonfinite result.
func GroupIndex[T Float](lambda T, n T, dnDlambda T) (T, error) {
	if e := checkArguments([]string{"lambda", "n", "dn_dlambda"}, []T{lambda, n, dnDlambda}, []rule{positive, positive, finiteRule}); e != nil {
		return 0, e
	}
	v := fma(-lambda, dnDlambda, n)
	return v, finite(v)
}

// GroupVelocityDispersion returns lambda^3*d2nDlambda2*1e9/(2*pi*c^2) in ps^2/km, with lambda in um, d2nDlambda2 in 1/um^2, c=299.792458 um/ps. InvalidInputError names lambda (positive) or d2n_dlambda2 (finite); NoValueError reports a nonfinite result.
func GroupVelocityDispersion[T Float](lambda T, d2nDlambda2 T) (T, error) {
	if e := checkArguments([]string{"lambda", "d2n_dlambda2"}, []T{lambda, d2nDlambda2}, []rule{positive, finiteRule}); e != nil {
		return 0, e
	}
	v := (((lambda * lambda) * lambda) * d2nDlambda2) * T(1770.837563524078)
	return v, finite(v)
}

// DispersionParameter returns -lambda*d2nDlambda2*1e6/c in ps/(nm km), with lambda in um, d2nDlambda2 in 1/um^2, c=299.792458 um/ps. InvalidInputError names lambda (positive) or d2n_dlambda2 (finite); NoValueError reports a nonfinite result.
func DispersionParameter[T Float](lambda T, d2nDlambda2 T) (T, error) {
	if e := checkArguments([]string{"lambda", "d2n_dlambda2"}, []T{lambda, d2nDlambda2}, []rule{positive, finiteRule}); e != nil {
		return 0, e
	}
	v := -((lambda * d2nDlambda2) * T(3335.6409519815206))
	return v, finite(v)
}

// AbbeNumber returns dimensionless (nd-1)/(nf-nc). InvalidInputError names the first nonpositive/nonfinite n_d, n_f, n_c; NoValueError reports equal nf/nc or a nonfinite result.
func AbbeNumber[T Float](nd T, nf T, nc T) (T, error) {
	if e := checkArguments([]string{"n_d", "n_f", "n_c"}, []T{nd, nf, nc}, []rule{positive, positive, positive}); e != nil {
		return 0, e
	}
	d := nf - nc
	if abs(d) <= 0 {
		return 0, &NoValueError{Reason: "n_f equals n_c: the Abbe number has no value"}
	}
	v := (nd - 1) / d
	return v, finite(v)
}

var (
	groupIndexSpec = &uspec{
		names: []string{"lambda", "n", "dn_dlambda"}, bounded: []bool{true, true, false},
		plain: func(x []float64) ([]float64, error) { v, e := GroupIndex(x[0], x[1], x[2]); return []float64{v}, e },
		grad:  func(x []float64) [][]float64 { return [][]float64{{-x[2], 1, -x[0]}} },
	}
	gvdSpec = &uspec{
		names: []string{"lambda", "d2n_dlambda2"}, bounded: []bool{true, false},
		plain: func(x []float64) ([]float64, error) {
			v, e := GroupVelocityDispersion(x[0], x[1])
			return []float64{v}, e
		},
		grad: func(x []float64) [][]float64 {
			return [][]float64{{3 * x[0] * x[0] * x[1] * 1770.837563524078, x[0] * x[0] * x[0] * 1770.837563524078}}
		},
	}
	dispersionSpec = &uspec{
		names: []string{"lambda", "d2n_dlambda2"}, bounded: []bool{true, false},
		plain: func(x []float64) ([]float64, error) { v, e := DispersionParameter(x[0], x[1]); return []float64{v}, e },
		grad: func(x []float64) [][]float64 {
			return [][]float64{{-x[1] * 3335.6409519815206, -x[0] * 3335.6409519815206}}
		},
	}
	abbeSpec = &uspec{
		names: []string{"n_d", "n_f", "n_c"}, bounded: []bool{true, true, true},
		plain: func(x []float64) ([]float64, error) { v, e := AbbeNumber(x[0], x[1], x[2]); return []float64{v}, e },
		grad: func(x []float64) [][]float64 {
			d := x[1] - x[2]
			return [][]float64{{1 / d, -(x[0] - 1) / (d * d), (x[0] - 1) / (d * d)}}
		},
		// The pole n_f = n_c is a seam: warn when n_f - n_c is within two standard deviations of zero.
		seam: func(x, _ []float64, w *Warning, sd func([]float64) (float64, error)) *Warning {
			if s, err := sd([]float64{0, 1, -1}); err == nil && s > 0 && math.Abs(x[1]-x[2]) <= 2*s {
				return near("n_f - n_c")
			}
			return w
		},
	}
)

// GroupIndexU propagates measured lambda, n and dnDlambda.
func GroupIndexU(lambda, n, dnDlambda Measured) (Uncertain, error) {
	f, err := groupIndexSpec.measured(lambda, n, dnDlambda)
	return first(f).Output, err
}

// GroupIndexPropagate propagates values [lambda, n, dn_dlambda] with an optional correlation matrix.
func GroupIndexPropagate(values, stdDev []float64, correlation [][]float64) (Propagated, error) {
	f, err := groupIndexSpec.run(values, stdDev, correlation, true)
	return first(f), err
}

// GroupVelocityDispersionU propagates measured lambda and d2nDlambda2.
func GroupVelocityDispersionU(lambda, d2nDlambda2 Measured) (Uncertain, error) {
	f, err := gvdSpec.measured(lambda, d2nDlambda2)
	return first(f).Output, err
}

// GroupVelocityDispersionPropagate propagates values [lambda, d2n_dlambda2] with an optional correlation matrix.
func GroupVelocityDispersionPropagate(values, stdDev []float64, correlation [][]float64) (Propagated, error) {
	f, err := gvdSpec.run(values, stdDev, correlation, true)
	return first(f), err
}

// DispersionParameterU propagates measured lambda and d2nDlambda2.
func DispersionParameterU(lambda, d2nDlambda2 Measured) (Uncertain, error) {
	f, err := dispersionSpec.measured(lambda, d2nDlambda2)
	return first(f).Output, err
}

// DispersionParameterPropagate propagates values [lambda, d2n_dlambda2] with an optional correlation matrix.
func DispersionParameterPropagate(values, stdDev []float64, correlation [][]float64) (Propagated, error) {
	f, err := dispersionSpec.run(values, stdDev, correlation, true)
	return first(f), err
}

// AbbeNumberU propagates measured nd, nf and nc. It warns when nf-nc is
// within two standard deviations of the pole at zero.
func AbbeNumberU(nd, nf, nc Measured) (Uncertain, error) {
	f, err := abbeSpec.measured(nd, nf, nc)
	return first(f).Output, err
}

// AbbeNumberPropagate propagates values [n_d, n_f, n_c] with an optional correlation matrix.
func AbbeNumberPropagate(values, stdDev []float64, correlation [][]float64) (Propagated, error) {
	f, err := abbeSpec.run(values, stdDev, correlation, true)
	return first(f), err
}
