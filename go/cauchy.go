package materialsoptical

import "math"

func positiveIndex[T Float](n T) (T, error) {
	if e := finite(n); e != nil {
		return 0, e
	}
	if n <= 0 {
		return 0, &NoValueError{Reason: "n is not greater than 0: no refractive index"}
	}
	return n, nil
}

func checkArguments[T Float](names []string, values []T, rules []rule) error {
	for i, v := range values {
		if e := check(names[i], v, rules[i]); e != nil {
			return e
		}
	}
	return nil
}

// Cauchy returns n=a+sum(c*lambda^p) in coefficient wavelength units. InvalidInputError names lambda (positive), a/terms (finite); NoValueError reports nonfinite/nonpositive n.
func Cauchy[T Float](lambda T, a T, terms [][2]T) (T, error) {
	if e := checkArguments([]string{"lambda", "a"}, []T{lambda, a}, []rule{positive, finiteRule}); e != nil {
		return 0, e
	}
	if e := checkRows[T]("terms", terms, []rule{finiteRule, finiteRule}); e != nil {
		return 0, e
	}
	n := a
	for _, r := range terms {
		n += T(r[0] * powf(lambda, r[1]))
	}
	return positiveIndex(n)
}

// Conrady returns n=a+b/lambda+c/lambda^3.5 with lambda in um. InvalidInputError names lambda (positive) or a/b/c (finite); NoValueError reports nonfinite/nonpositive n.
func Conrady[T Float](lambda T, a T, b T, c T) (T, error) {
	if e := checkArguments([]string{"lambda", "a", "b", "c"}, []T{lambda, a, b, c}, []rule{positive, finiteRule, finiteRule, finiteRule}); e != nil {
		return 0, e
	}
	return positiveIndex(T(a+b/lambda) + c/powf(lambda, T(3.5)))
}

// Herzberger returns c1+c2*L+c3*L^2+c4*lambda^2+c5*lambda^4+c6*lambda^6, L=1/(lambda^2-0.028), lambda in um. InvalidInputError names lambda (positive) or c (finite); NoValueError reports poles or nonfinite/nonpositive n.
func Herzberger[T Float](lambda T, c [6]T) (T, error) {
	if e := check("lambda", lambda, positive); e != nil {
		return 0, e
	}
	for _, v := range c {
		if e := check("c", v, finiteRule); e != nil {
			return 0, e
		}
	}
	d := fma(lambda, lambda, -T(0.028))
	if abs(d) <= 0 {
		return 0, &NoValueError{Reason: "the wavelength is at the pole of the model"}
	}
	l, l2 := 1/d, lambda*lambda
	n := c[0] + T(c[1]*l)
	n += T(T(c[2]*l) * l)
	n += T(c[3] * l2)
	n += T(T(c[4]*l2) * l2)
	n += T(T(T(c[5]*l2)*l2) * l2)
	return positiveIndex(n)
}

func powerDerivatives[T Float](lambda T, terms [][2]T) (T, T) {
	var dn, d2n T
	for _, r := range terms {
		c, p := r[0], r[1]
		if abs(c) <= 0 || abs(p) <= 0 {
			continue
		}
		dn += T(T(c*p) * powf(lambda, p-1))
		if abs(p-1) > 0 {
			d2n += T(T(T(c*p)*(p-1)) * powf(lambda, p-2))
		}
	}
	return dn, d2n
}

func derivativeResult[T Float](n, dn, d2n T) ([3]T, error) {
	if e := finite(dn); e != nil {
		return [3]T{}, e
	}
	return [3]T{n, dn, d2n}, finite(d2n)
}

// CauchyDerivatives returns [n,sum(c*p*lambda^(p-1)),sum(c*p*(p-1)*lambda^(p-2))], in index and inverse wavelength units to powers 1 and 2. Errors are those of Cauchy, plus NoValueError for nonfinite derivatives.
func CauchyDerivatives[T Float](lambda T, a T, terms [][2]T) ([3]T, error) {
	n, e := Cauchy(lambda, a, terms)
	if e != nil {
		return [3]T{}, e
	}
	dn, d2n := powerDerivatives(lambda, terms)
	return derivativeResult(n, dn, d2n)
}

// ConradyDerivatives returns [n,n prime,n double prime] by differentiating powers -1 and -3.5, in index, 1/um and 1/um^2. Errors are those of Conrady, plus NoValueError for nonfinite derivatives.
func ConradyDerivatives[T Float](lambda T, a T, b T, c T) ([3]T, error) {
	n, e := Conrady(lambda, a, b, c)
	if e != nil {
		return [3]T{}, e
	}
	dn, d2n := powerDerivatives(lambda, [][2]T{{b, -1}, {c, -3.5}})
	return derivativeResult(n, dn, d2n)
}

// HerzbergerDerivatives returns [n,n prime,n double prime], with L prime=-2*lambda*L^2 and L double prime=8*lambda^2*L^3-2*L^2, in index, 1/um and 1/um^2. Errors are those of Herzberger, plus NoValueError for nonfinite derivatives.
func HerzbergerDerivatives[T Float](lambda T, c [6]T) ([3]T, error) {
	n, e := Herzberger(lambda, c)
	if e != nil {
		return [3]T{}, e
	}
	l := 1 / fma(lambda, lambda, -T(0.028))
	l2 := lambda * lambda
	lp := -2 * lambda * l * l
	lpp := T(8*l2*l*l*l) - T(2*l*l)
	dn := T(T(T(c[1]*lp)+T(2*c[2]*l*lp)) + T(2*c[3]*lambda))
	dn = T(dn+T(4*c[4]*l2*lambda)) + T(6*c[5]*l2*l2*lambda)
	d2n := T(T(c[1]*lpp)+T(2*c[2]*(T(lp*lp)+T(l*lpp)))) + T(2*c[3])
	d2n = T(d2n+T(12*c[4]*l2)) + T(30*c[5]*l2*l2)
	return derivativeResult(n, dn, d2n)
}

// coefficientPower returns c/x^p, and 0 for a zero coefficient.
func coefficientPower(c, x, p float64) float64 {
	if math.Abs(c) <= 0 {
		return 0
	}
	return c / math.Pow(x, p)
}

var (
	conradySpec = &uspec{
		names: []string{"lambda", "a", "b", "c"}, bounded: []bool{true, false, false, false},
		plain: func(x []float64) ([]float64, error) { v, e := Conrady(x[0], x[1], x[2], x[3]); return []float64{v}, e },
		grad: func(x []float64) [][]float64 {
			return [][]float64{{coefficientPower(-x[2], x[0], 2) + coefficientPower(-3.5*x[3], x[0], 4.5), 1, 1 / x[0], 1 / math.Pow(x[0], 3.5)}}
		},
	}
	conradyDerivativesSpec = &uspec{
		names: []string{"lambda", "a", "b", "c"}, bounded: []bool{true, false, false, false},
		plain: func(x []float64) ([]float64, error) {
			v, e := ConradyDerivatives(x[0], x[1], x[2], x[3])
			return v[:], e
		},
		grad: func(x []float64) [][]float64 {
			w := x[0]
			return [][]float64{
				{coefficientPower(-x[2], w, 2) + coefficientPower(-3.5*x[3], w, 4.5), 1, 1 / w, 1 / math.Pow(w, 3.5)},
				{coefficientPower(2*x[2], w, 3) + coefficientPower(15.75*x[3], w, 5.5), 0, -1 / (w * w), -3.5 / math.Pow(w, 4.5)},
				{coefficientPower(-6*x[2], w, 4) + coefficientPower(-86.625*x[3], w, 6.5), 0, 2 / math.Pow(w, 3), 15.75 / math.Pow(w, 5.5)},
			}
		},
	}
)

// ConradyU propagates measured lambda, a, b and c.
func ConradyU(lambda, a, b, c Measured) (Uncertain, error) {
	f, err := conradySpec.measured(lambda, a, b, c)
	return first(f).Output, err
}

// ConradyPropagate propagates values [lambda, a, b, c] with an optional correlation matrix.
func ConradyPropagate(values, stdDev []float64, correlation [][]float64) (Propagated, error) {
	f, err := conradySpec.run(values, stdDev, correlation, true)
	return first(f), err
}

// ConradyDerivativesU propagates measured lambda, a, b and c into n, n prime and n double prime.
// An output without a finite slope has an Err; the call fails when none remains.
func ConradyDerivativesU(lambda, a, b, c Measured) (DerivativeU, error) {
	f, err := conradyDerivativesSpec.measured(lambda, a, b, c)
	if err != nil {
		return DerivativeU{}, err
	}
	return DerivativeU{f[0].Field(), f[1].Field(), f[2].Field()}, nil
}

// ConradyDerivativesPropagate propagates values [lambda, a, b, c] with an optional correlation matrix.
func ConradyDerivativesPropagate(values, stdDev []float64, correlation [][]float64) (DerivativePropagated, error) {
	f, err := conradyDerivativesSpec.run(values, stdDev, correlation, true)
	if err != nil {
		return DerivativePropagated{}, err
	}
	return DerivativePropagated{f[0], f[1], f[2]}, nil
}
