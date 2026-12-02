package materialsoptical

import "errors"

func denominator[T Float](omega, w, damping T) (Complex[T], error) {
	q := NewComplex(T(w-omega)*T(w+omega), -damping)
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
	z := ComplexReal(T(omegaP/omega) * omegaP).div(NewComplex(omega, gamma))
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
		q, e := denominator(omega, o[1], T(o[2]*omega))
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
	z :=ComplexReal(T(f0*T(omegaP/omega)) * omegaP).div(NewComplex(omega, gamma0))
	eps := ComplexReal(T(1)).sub(z)
	p2 := omegaP * omegaP
	for _, o := range oscillators {
		q, e := denominator(omega, o[1], T(omega*o[2]))
		if e != nil {
			return Complex[T]{}, e
		}
		eps = eps.add(ComplexReal(T(o[0] * p2)).div(q))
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
	if T(c*T(0.5)) >= e0 {
		return Complex[T]{}, &InvalidInputError{Name: "c", Reason: "must be less than twice e0"}
	}
	if abs(a) <= 0 {
		return ComplexReal(epsInf), nil
	}
	e, g, width := energy/e0, eg/e0, c/e0
	strength := T(a/e0) * width
	delta := T((e0-energy)/e0) * T((e0+energy)/e0)
	den := T(delta*delta) + T(T(width*width)*e)*e
	re := epsInf + T(T(T(T(2)/T(3.141592653589793))*strength)*taucIntegral(e, g, width, den))
	var im T
	if energy > eg {
		im = T(T(strength*T((energy-eg)/e0))*T((energy-eg)/e0)) / T(den*e)
	}
	return finitePermittivity(NewComplex(re, im))
}

func taucIntegral[T Float](e, g, c, den T) T {
	alpha := sqrt(T(T(2)-c) * T(T(2)+c))
	h := T(c*c) - 2
	qp := T(g*g) + T(alpha*g) + 1
	qm := T(T(g-1)*T(g-1)) + T(T(c*c)/T(2+alpha))*g
	angle := T(T(2)/c) * (atan2(c, T(2*g)+alpha) + atan2(c, T(2*g)-alpha))
	logRatio := ln(qp) - ln(qm)
	i0 := (angle - logRatio/alpha) / 4
	i2 := (angle + logRatio/alpha) / 4
	i1 := atan2(T(alpha*c), T(T(2*g)*g)+h) / T(alpha*c)
	u := T(-2*g) / den
	v := T(T(e*e)+T(g*g)) / den
	minus, plus := e-g, e+g
	var edge T
	if abs(minus) > 0 {
		edge = T(minus*minus) * ln(abs(minus))
	}
	logs := T(T(T(plus*plus)*ln(plus))-edge)/T(T(2*e)*den) - T(g/T(2*den))*(ln(qp)+ln(qm))
	return logs - T(v*i2) - T(T(u*T(T(e*e)+T(h*0.5)))*i1) + T(T(1)-T(v*T(T(e*e)+h)))*i0
}
