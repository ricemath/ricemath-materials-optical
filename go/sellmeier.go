package materialsoptical

func sellmeierPole() error {
	return &NoValueError{Reason: "the wavelength is at a resonance of the model"}
}

func checkSellmeier1[T Float](lambda, a T, terms [][2]T) error {
	if e := check("lambda", lambda, positive); e != nil {
		return e
	}
	if e := check("a", a, finiteRule); e != nil {
		return e
	}
	return checkRows[T]("terms", terms, []rule{finiteRule, nonNegative})
}

func sellmeierFactors[T Float](lambda, c T) (T, T, error) {
	below := lambda - c
	if abs(below) <= 0 {
		return 0, 0, sellmeierPole()
	}
	return lambda / below, lambda / (lambda + c), nil
}

// Sellmeier returns n=sqrt(1+a+sum(b*lambda^2/(lambda^2-c^2))) (formula 1), lambda and c in the same unit (um for refractiveindex.info). InvalidInputError names lambda (positive), a or terms (finite, c not negative); NoValueError reports a pole (lambda=c), or a nonfinite or nonpositive n^2.
func Sellmeier[T Float](lambda T, a T, terms [][2]T) (T, error) {
	if e := checkSellmeier1(lambda, a, terms); e != nil {
		return 0, e
	}
	s := 1 + a
	for _, r := range terms {
		u, v, e := sellmeierFactors(lambda, r[1])
		if e != nil {
			return 0, e
		}
		s += T(r[0] * T(u*v))
	}
	return squareIndex(s)
}

// Sellmeier2 returns n=sqrt(1+a+sum(b*lambda^2/(lambda^2-c))) (formula 2), c in the square of the wavelength unit. InvalidInputError names lambda (positive), a or terms (finite); NoValueError reports a zero denominator, or a nonfinite or nonpositive n^2.
func Sellmeier2[T Float](lambda T, a T, terms [][2]T) (T, error) {
	if e := check("lambda", lambda, positive); e != nil {
		return 0, e
	}
	if e := check("a", a, finiteRule); e != nil {
		return 0, e
	}
	if e := checkRows[T]("terms", terms, []rule{finiteRule, finiteRule}); e != nil {
		return 0, e
	}
	square := T(lambda * lambda)
	s := 1 + a
	for _, r := range terms {
		d := fma(lambda, lambda, -r[1])
		if abs(d) <= 0 {
			return 0, sellmeierPole()
		}
		s += T(r[0] * T(square/d))
	}
	return squareIndex(s)
}

// SellmeierDerivatives returns [n, dn/dlambda, d2n/dlambda2] of formula 1, in index, 1/lambda and 1/lambda^2 units. Errors are those of Sellmeier, plus NoValueError for nonfinite derivatives.
func SellmeierDerivatives[T Float](lambda T, a T, terms [][2]T) ([3]T, error) {
	if e := checkSellmeier1(lambda, a, terms); e != nil {
		return [3]T{}, e
	}
	s, s1, s2 := 1+a, T(0), T(0)
	for _, r := range terms {
		b, c := r[0], r[1]
		u, v, e := sellmeierFactors(lambda, c)
		if e != nil {
			return [3]T{}, e
		}
		q := T(u * v)
		w := T(T(c/(lambda-c)) * T(c/(lambda+c)))
		t := T(b * w)
		s += T(b * q)
		s1 -= T(T(T(2*t)*q) / lambda)
		s2 += T(T(T(T(2*t)*T(T(3*q)+w))*q) / T(lambda*lambda))
	}
	return fromSums([3]T{s, s1, s2})
}
