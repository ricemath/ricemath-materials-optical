package materialsoptical

import "errors"

func denominator[T Float](omega, w, damping T) (Complex[T], error) {
	diff := T(w - omega)
	sum := T(w + omega)
	q := NewComplex(T(diff*sum), -damping)
	if abs(q.Re) <= 0 && abs(q.Im) <= 0 {
		return q, &NoValueError{Reason: "the frequency is at an undamped resonance"}
	}
	return q, nil
}

func finitePermittivity[T Float](eps Complex[T]) (Complex[T], error) {
	return eps, errors.Join(finite(eps.Re), finite(eps.Im))
}

var oscillatorRules = []rule{finiteRule, nonNegative, nonNegative}

// Drude returns eps_inf-omegaP^2/(omega*(omega+i*gamma)), dimensionless, with omega, omegaP and gamma in one energy or frequency unit. InvalidInputError names, in order, omega (positive), eps_inf (finite), omega_p and gamma (not negative); NoValueError reports a nonfinite part.
func Drude[T Float](omega T, epsInf T, omegaP T, gamma T) (Complex[T], error) {
	if e := checkArguments([]string{"omega", "eps_inf", "omega_p", "gamma"}, []T{omega, epsInf, omegaP, gamma}, []rule{positive, finiteRule, nonNegative, nonNegative}); e != nil {
		return Complex[T]{}, e
	}
	ratio := T(omegaP / omega)
	num := T(ratio * omegaP)
	z := ComplexReal(num).div(NewComplex(omega, gamma))
	return finitePermittivity(ComplexReal(epsInf).sub(z))
}

// Lorentz returns eps_inf+sum a/(w^2-omega^2-i*g*omega) over oscillators {a, w, g}, dimensionless; omega, w and g share one unit. InvalidInputError names omega (positive), eps_inf (finite) or oscillators (a finite, w and g not negative); NoValueError reports an undamped pole or a nonfinite part.
func Lorentz[T Float](omega T, epsInf T, oscillators [][3]T) (Complex[T], error) {
	if e := checkArguments([]string{"omega", "eps_inf"}, []T{omega, epsInf}, []rule{positive, finiteRule}); e != nil {
		return Complex[T]{}, e
	}
	if e := checkRows[T]("oscillators", oscillators, oscillatorRules); e != nil {
		return Complex[T]{}, e
	}
	eps := ComplexReal(epsInf)
	for _, o := range oscillators {
		damping := T(o[2] * omega)
		q, e := denominator(omega, o[1], damping)
		if e != nil {
			return Complex[T]{}, e
		}
		eps = eps.add(ComplexReal(o[0]).div(q))
	}
	return finitePermittivity(eps)
}

// DrudeLorentz returns 1-f0*omegaP^2/(omega*(omega+i*gamma0)) plus sum f*omegaP^2/(w^2-omega^2-i*g*omega) over oscillators {f, w, g}, dimensionless. InvalidInputError names omega (positive), omega_p, f0, gamma0 (not negative) or oscillators (f finite, w and g not negative); NoValueError reports an undamped pole or a nonfinite part.
func DrudeLorentz[T Float](omega T, omegaP T, f0 T, gamma0 T, oscillators [][3]T) (Complex[T], error) {
	if e := checkArguments([]string{"omega", "omega_p", "f0", "gamma0"}, []T{omega, omegaP, f0, gamma0}, []rule{positive, nonNegative, nonNegative, nonNegative}); e != nil {
		return Complex[T]{}, e
	}
	if e := checkRows[T]("oscillators", oscillators, oscillatorRules); e != nil {
		return Complex[T]{}, e
	}
	ratio := T(omegaP / omega)
	scaled := T(f0 * ratio)
	num := T(scaled * omegaP)
	z := ComplexReal(num).div(NewComplex(omega, gamma0))
	eps := ComplexReal(T(1)).sub(z)
	p2 := T(omegaP * omegaP)
	for _, o := range oscillators {
		damping := T(omega * o[2])
		q, e := denominator(omega, o[1], damping)
		if e != nil {
			return Complex[T]{}, e
		}
		strength := T(o[0] * p2)
		eps = eps.add(ComplexReal(strength).div(q))
	}
	return finitePermittivity(eps)
}

// TaucLorentz returns the Tauc-Lorentz permittivity at energy (eV) with epsInf, a (eV), e0 (eV), c (eV) and eg (eV); Im is zero at or below eg and Re follows by Kramers-Kronig. InvalidInputError names, in order, energy, eps_inf, a, e0, c, eg, then c when c/2>=e0; NoValueError reports a nonfinite part.
func TaucLorentz[T Float](energy T, epsInf T, a T, e0 T, c T, eg T) (Complex[T], error) {
	names := []string{"energy", "eps_inf", "a", "e0", "c", "eg"}
	rules := []rule{positive, finiteRule, nonNegative, positive, positive, nonNegative}
	if e := checkArguments(names, []T{energy, epsInf, a, e0, c, eg}, rules); e != nil {
		return Complex[T]{}, e
	}
	half := T(c * T(0.5))
	if half >= e0 {
		return Complex[T]{}, &InvalidInputError{Name: "c", Reason: "must be less than twice e0"}
	}
	if abs(a) <= 0 {
		return ComplexReal(epsInf), nil
	}
	e := T(energy / e0)
	g := T(eg / e0)
	width := T(c / e0)
	ae := T(a / e0)
	strength := T(ae * width)
	d1 := T(e0 - energy)
	d2 := T(e0 + energy)
	d1 = T(d1 / e0)
	d2 = T(d2 / e0)
	delta := T(d1 * d2)
	dd := T(delta * delta)
	ww := T(width * width)
	we := T(ww * e)
	wee := T(we * e)
	den := T(dd + wee)
	twoOverPi := T(T(2) / T(3.141592653589793))
	scale := T(twoOverPi * strength)
	integral := taucIntegral(e, g, width, den)
	part := T(scale * integral)
	re := T(epsInf + part)
	var im T
	if energy > eg {
		x := T(energy - eg)
		x = T(x / e0)
		y := T(energy - eg)
		y = T(y / e0)
		sx := T(strength * x)
		sxy := T(sx * y)
		de := T(den * e)
		im = T(sxy / de)
	}
	return finitePermittivity(NewComplex(re, im))
}

// taucIntegral evaluates the closed-form Kramers-Kronig integral in reduced units.
func taucIntegral[T Float](e, g, c, den T) T {
	two := T(2)
	a1 := T(two - c)
	a2 := T(two + c)
	alpha := sqrt(T(a1 * a2))
	cc := T(c * c)
	h := T(cc - two)
	gg := T(g * g)
	ag := T(alpha * g)
	qp := T(gg + ag)
	qp = T(qp + 1)
	gm := T(g - 1)
	gm2 := T(gm * gm)
	cc2 := T(cc / T(two+alpha))
	qm := T(gm2 + T(cc2*g))
	twoG := T(two * g)
	at1 := atan2(c, T(twoG+alpha))
	at2 := atan2(c, T(twoG-alpha))
	angle := T(T(two/c) * T(at1+at2))
	logRatio := T(ln(qp) - ln(qm))
	lr := T(logRatio / alpha)
	i0 := T(T(angle-lr) / 4)
	i2 := T(T(angle+lr) / 4)
	ac := T(alpha * c)
	twoGG := T(twoG * g)
	i1 := T(atan2(ac, T(twoGG+h)) / ac)
	u := T(T(-2*g) / den)
	e2 := T(e * e)
	v := T(T(e2+gg) / den)
	logs := taucLogs(e, g, den, qp, qm)
	vi2 := T(v * i2)
	hh := T(h * T(0.5))
	mid := T(u * T(e2+hh))
	ui1 := T(mid * i1)
	eh := T(e2 + h)
	veh := T(v * eh)
	coef := T(T(1) - veh)
	tail := T(coef * i0)
	r := T(logs - vi2)
	r = T(r - ui1)
	return T(r + tail)
}

// taucLogs evaluates the logarithmic terms of the reduced integral.
func taucLogs[T Float](e, g, den, qp, qm T) T {
	two := T(2)
	minus := T(e - g)
	plus := T(e + g)
	var edge T
	if abs(minus) > 0 {
		edge = T(T(minus*minus) * ln(abs(minus)))
	}
	p2 := T(plus * plus)
	cube := T(p2 * ln(plus))
	top := T(cube - edge)
	d2 := T(T(two*e) * den)
	first := T(top / d2)
	gd := T(g / T(two*den))
	second := T(gd * T(ln(qp)+ln(qm)))
	return T(first - second)
}
