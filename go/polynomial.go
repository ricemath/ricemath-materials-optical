package materialsoptical

func squareIndex[T Float](s T) (T, error) {
	if e := finite(s); e != nil {
		return 0, e
	}
	if s <= 0 {
		return 0, &NoValueError{Reason: "n^2 is not greater than 0: no real refractive index"}
	}
	return sqrt(s), nil
}

func checkFormula4[T Float](lambda T, c [17]T) error {
	if e := check("lambda", lambda, positive); e != nil {
		return e
	}
	for i, v := range c {
		r := finiteRule
		if i == 3 || i == 7 {
			r = nonNegative
		}
		if e := check("c", v, r); e != nil {
			return e
		}
	}
	return nil
}

func checkPolynomial[T Float](lambda, a T, terms [][2]T) error {
	return checkHead(lambda, a, terms, finiteRule)
}

func checkHead[T Float](lambda, a T, terms [][2]T, second rule) error {
	if e := check("lambda", lambda, positive); e != nil {
		return e
	}
	if e := check("a", a, finiteRule); e != nil {
		return e
	}
	return checkRows[T]("terms", terms, []rule{finiteRule, second})
}

// Polynomial returns n=sqrt(a+sum(c*lambda^p)) (formula 3), lambda in the unit of the coefficients. InvalidInputError names lambda (positive), a or terms (finite); NoValueError reports a nonfinite or nonpositive n^2.
func Polynomial[T Float](lambda T, a T, terms [][2]T) (T, error) {
	if e := checkPolynomial(lambda, a, terms); e != nil {
		return 0, e
	}
	s := a
	for _, r := range terms {
		if abs(r[0]) <= 0 {
			continue
		}
		s += T(r[0] * powf(lambda, r[1]))
	}
	return squareIndex(s)
}

// poleTerm returns k*lambda^e/d and the denominator d of a rational term of formula 4.
func poleTerm[T Float](lambda, k, e, r, f T) (T, T, error) {
	d := fma(lambda, lambda, -powf(r, f))
	if abs(d) <= 0 {
		return 0, 0, &NoValueError{Reason: "the wavelength is at a resonance of the model"}
	}
	return T(T(k*powf(lambda, e)) / d), d, nil
}

// Formula4 returns n=sqrt(C1+C2*lambda^C3/(lambda^2-C4^C5)+C6*lambda^C7/(lambda^2-C8^C9)+C10*lambda^C11+...+C16*lambda^C17) (formula 4), lambda in the unit of the coefficients. InvalidInputError names lambda (positive) or c (finite, C4 and C8 not negative); NoValueError reports a pole, or a nonfinite or nonpositive n^2.
func Formula4[T Float](lambda T, c [17]T) (T, error) {
	if e := checkFormula4(lambda, c); e != nil {
		return 0, e
	}
	s := c[0]
	for _, i := range [2]int{1, 5} {
		if abs(c[i]) <= 0 {
			continue
		}
		t, _, e := poleTerm(lambda, c[i], c[i+1], c[i+2], c[i+3])
		if e != nil {
			return 0, e
		}
		s += t
	}
	var store [8][2]T
	for _, r := range pairsOf(c[9:], &store) {
		s += T(r[0] * powf(lambda, r[1]))
	}
	return squareIndex(s)
}

func addPower[T Float](sums *[3]T, lambda, k, e T) {
	sums[0] += T(k * powf(lambda, e))
	if abs(e) <= 0 {
		return
	}
	sums[1] += T(T(k*e) * powf(lambda, e-1))
	if abs(e-1) > 0 {
		sums[2] += T(T(T(k*e)*(e-1)) * powf(lambda, e-2))
	}
}

func fromSums[T Float](sums [3]T) ([3]T, error) {
	n, e := squareIndex(sums[0])
	if e != nil {
		return [3]T{}, e
	}
	dn := T(sums[1] / T(2*n))
	if e := finite(dn); e != nil {
		return [3]T{}, e
	}
	d2n := T(T(sums[2]-T(T(2*dn)*dn)) / T(2*n))
	if e := finite(d2n); e != nil {
		return [3]T{}, e
	}
	return [3]T{n, dn, d2n}, nil
}

// PolynomialDerivatives returns [n, dn/dlambda, d2n/dlambda2] of formula 3, in index and inverse wavelength units to powers 1 and 2. Errors are those of Polynomial, plus NoValueError for nonfinite derivatives.
func PolynomialDerivatives[T Float](lambda T, a T, terms [][2]T) ([3]T, error) {
	if e := checkPolynomial(lambda, a, terms); e != nil {
		return [3]T{}, e
	}
	sums := [3]T{a, 0, 0}
	for _, r := range terms {
		if abs(r[0]) > 0 {
			addPower(&sums, lambda, r[0], r[1])
		}
	}
	return fromSums(sums)
}

// Formula4Derivatives returns [n, dn/dlambda, d2n/dlambda2] of formula 4, in index and inverse wavelength units to powers 1 and 2. Errors are those of Formula4, plus NoValueError for nonfinite derivatives.
func Formula4Derivatives[T Float](lambda T, c [17]T) ([3]T, error) {
	if e := checkFormula4(lambda, c); e != nil {
		return [3]T{}, e
	}
	sums := [3]T{c[0], 0, 0}
	for _, i := range [2]int{1, 5} {
		if abs(c[i]) <= 0 {
			continue
		}
		t, d, e := poleTerm(lambda, c[i], c[i+1], c[i+2], c[i+3])
		if e != nil {
			return [3]T{}, e
		}
		ev := c[i+1]
		u := T(T(ev/lambda) - T(T(2*lambda)/d))
		ll := T(lambda * lambda)
		q := T(T(u*u) - T(ev/ll))
		q = T(q-T(2/d)) + T(T(4*ll)/T(d*d))
		sums[0] += t
		sums[1] += T(t * u)
		sums[2] += T(t * q)
	}
	var store [8][2]T
	for _, r := range pairsOf(c[9:], &store) {
		addPower(&sums, lambda, r[0], r[1])
	}
	return fromSums(sums)
}
