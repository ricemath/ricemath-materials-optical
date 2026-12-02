package materialsoptical

// GroupIndex returns n-lambda*dnDlambda, with wavelength and its derivative in matching units.
// InvalidInputError names the first invalid lambda/n (positive) or dn_dlambda (finite); NoValueError means a nonfinite result.
func GroupIndex[T Float](lambda T, n T, dnDlambda T) (T, error) {
	if e := checkArguments([]string{"lambda", "n", "dn_dlambda"}, []T{lambda, n, dnDlambda}, []rule{positive, positive, finiteRule}); e != nil {
		return 0, e
	}
	v := fma(-lambda, dnDlambda, n)
	return v, finite(v)
}

// GroupVelocityDispersion returns lambda^3*d2nDlambda2*1e9/(2*pi*c^2) in ps^2/km,
// for lambda in um, d2nDlambda2 in 1/um^2, c=299.792458 um/ps. InvalidInputError names lambda (positive) or d2n_dlambda2 (finite); NoValueError means a nonfinite result.
func GroupVelocityDispersion[T Float](lambda T, d2nDlambda2 T) (T, error) {
	if e := checkArguments([]string{"lambda", "d2n_dlambda2"}, []T{lambda, d2nDlambda2}, []rule{positive, finiteRule}); e != nil {
		return 0, e
	}
	v := (((lambda * lambda) * lambda) * d2nDlambda2) * T(1770.837563524078)
	return v, finite(v)
}

// DispersionParameter returns -lambda*d2nDlambda2*1e6/c in ps/(nm km),
// for lambda in um, d2nDlambda2 in 1/um^2, c=299.792458 um/ps. InvalidInputError names lambda (positive) or d2n_dlambda2 (finite); NoValueError means a nonfinite result.
func DispersionParameter[T Float](lambda T, d2nDlambda2 T) (T, error) {
	if e := checkArguments([]string{"lambda", "d2n_dlambda2"}, []T{lambda, d2nDlambda2}, []rule{positive, finiteRule}); e != nil {
		return 0, e
	}
	v := -((lambda * d2nDlambda2) * T(3335.6409519815206))
	return v, finite(v)
}

// AbbeNumber returns the dimensionless (nd-1)/(nf-nc).
// InvalidInputError names the first nonpositive/nonfinite n_d, n_f, n_c; NoValueError means equal nf/nc or a nonfinite result.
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
