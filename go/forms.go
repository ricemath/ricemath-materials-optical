package materialsoptical

func formsPole() error {
	return &NoValueError{Reason: "the wavelength is at a pole of the model"}
}

func formsCheck[T Float](lambda T, c []T) error {
	if e := check("lambda", lambda, positive); e != nil {
		return e
	}
	for _, v := range c {
		if e := check("c", v, finiteRule); e != nil {
			return e
		}
	}
	return nil
}

func formsSquare[T Float](s T) (T, error) {
	if e := finite(s); e != nil {
		return 0, e
	}
	if s <= 0 {
		return 0, &NoValueError{Reason: "n^2 is not greater than 0: no real refractive index"}
	}
	return sqrt(s), nil
}

// Gas returns formula 6, n=1+a+sum(b/(c-lambda^-2)), in coefficient wavelength units.
// InvalidInputError names lambda (positive), a or terms (finite); NoValueError reports poles or a nonfinite/nonpositive index.
func Gas[T Float](lambda T, a T, terms [][2]T) (T, error) {
	if e := checkArguments([]string{"lambda", "a"}, []T{lambda, a}, []rule{positive, finiteRule}); e != nil {
		return 0, e
	}
	if e := checkRows[T]("terms", terms, []rule{finiteRule, finiteRule}); e != nil {
		return 0, e
	}
	u, m := 1/(lambda*lambda), a
	for _, row := range terms {
		d := row[1] - u
		if abs(d) <= 0 {
			return 0, formsPole()
		}
		m += row[0] / d
	}
	n := 1 + m
	if e := finite(n); e != nil {
		return 0, e
	}
	if n <= 0 {
		return 0, &NoValueError{Reason: "n is not greater than 0"}
	}
	return n, nil
}

// Retro returns formula 8, n=sqrt((1+2*r)/(1-r)), r=c1+c2*lambda^2/(lambda^2-c3)+c4*lambda^2, in um.
// InvalidInputError names lambda (positive) or c (finite); NoValueError reports poles, r>=1 or nonfinite/nonpositive n^2.
func Retro[T Float](lambda T, c [4]T) (T, error) {
	if e := formsCheck(lambda, c[:]); e != nil {
		return 0, e
	}
	l2, d := lambda*lambda, fma(lambda, lambda, -c[2])
	if abs(d) <= 0 {
		return 0, formsPole()
	}
	r := (c[0] + T(c[1]*l2)/d) + T(c[3]*l2)
	if r >= 1 {
		return 0, &NoValueError{Reason: "the Lorentz-Lorenz sum is at least 1"}
	}
	return formsSquare((1 + T(2*r)) / (1 - r))
}

// Exotic returns formula 9, n=sqrt(c1+c2/(lambda^2-c3)+c4*(lambda-c5)/((lambda-c5)^2+c6)), in um.
// InvalidInputError names lambda (positive) or c (finite); NoValueError reports poles or nonfinite/nonpositive n^2.
func Exotic[T Float](lambda T, c [6]T) (T, error) {
	if e := formsCheck(lambda, c[:]); e != nil {
		return 0, e
	}
	d := fma(lambda, lambda, -c[2])
	if abs(d) <= 0 {
		return 0, formsPole()
	}
	e := lambda - c[4]
	g := T(e*e) + c[5]
	if abs(g) <= 0 {
		return 0, formsPole()
	}
	return formsSquare((c[0] + c[1]/d) + T(c[3]*e)/g)
}

// GasDerivatives returns formula 6 [n,n prime,n double prime], using u=lambda^-2 and d=c-u.
// Units are index and inverse coefficient wavelength units to powers 1 and 2.
// Errors are those of Gas, plus NoValueError for nonfinite derivatives.
func GasDerivatives[T Float](lambda T, a T, terms [][2]T) ([3]T, error) {
	n, e := Gas(lambda, a, terms)
	if e != nil {
		return [3]T{}, e
	}
	u := 1 / (lambda * lambda)
	up := -2 * u / lambda
	upp := 6 * (u / lambda) / lambda
	var dn, d2n T
	for _, row := range terms {
		if abs(row[0]) <= 0 {
			continue
		}
		d := row[1] - u
		q := (row[0] / d) / d
		dn += T(q * up)
		d2n += T(q * (upp + T(2*up*(up/d))))
	}
	return derivativeResult(n, dn, d2n)
}

// RetroDerivatives returns formula 8 [n,n prime,n double prime], differentiating r then (1+2*r)/(1-r).
// Units are index, 1/um and 1/um^2. Errors are those of Retro, plus NoValueError for nonfinite derivatives.
func RetroDerivatives[T Float](lambda T, c [4]T) ([3]T, error) {
	n, e := Retro(lambda, c)
	if e != nil {
		return [3]T{}, e
	}
	l2, d := lambda*lambda, fma(lambda, lambda, -c[2])
	r := (c[0] + T(c[1]*l2)/d) + T(c[3]*l2)
	q := (c[1] / d) * (c[2] / d)
	rp := T(-2*q*lambda) + T(2*c[3]*lambda)
	rpp := T(q*(T(8*(l2/d))-2)) + T(2*c[3])
	h := 1 - r
	sp := 3 * (rp / h) / h
	spp := (3 / h) * ((rpp + T(2*rp*(rp/h))) / h)
	dn := sp / (2 * n)
	d2n := (spp - T(2*dn*dn)) / (2 * n)
	return derivativeResult(n, dn, d2n)
}

// ExoticDerivatives returns formula 9 [n,n prime,n double prime], differentiating s=n^2 then sqrt(s).
// Units are index, 1/um and 1/um^2. Errors are those of Exotic, plus NoValueError for nonfinite derivatives.
func ExoticDerivatives[T Float](lambda T, c [6]T) ([3]T, error) {
	n, err := Exotic(lambda, c)
	if err != nil {
		return [3]T{}, err
	}
	d := fma(lambda, lambda, -c[2])
	e := lambda - c[4]
	g := T(e*e) + c[5]
	q := (c[1] / d) / d
	t := (c[3] / g) / g
	sp := T(-2*q*lambda) + T(t*(c[5]-T(e*e)))
	spp := T(q*(T(8*((lambda*lambda)/d))-2)) + T(2*t*(e/g)*(T(e*e)-T(3*c[5])))
	dn := sp / (2 * n)
	d2n := (spp - T(2*dn*dn)) / (2 * n)
	return derivativeResult(n, dn, d2n)
}
