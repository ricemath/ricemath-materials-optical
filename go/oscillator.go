package materialsoptical

import (
	"errors"
	"math"
)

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

// taucGradient differentiates the Tauc-Lorentz real and imaginary parts forward.
func taucGradient(x []float64) (re, im jet) {
	in := make([]jet, 6)
	for i := range in {
		in[i] = jetVar(x[i], 6, i)
	}
	k := func(v float64) jet { return jetVar(v, 6, -1) }
	energy, eps, a, e0, c, eg := in[0], in[1], in[2], in[3], in[4], in[5]
	e, g, width := energy.op('/', e0), eg.op('/', e0), c.op('/', e0)
	strength := a.op('/', e0).op('*', width)
	delta := e0.op('-', energy).op('/', e0).op('*', e0.op('+', energy).op('/', e0))
	den := delta.op('*', delta).op('+', width.op('*', width).op('*', e).op('*', e))
	alpha := k(2).op('-', width).op('*', k(2).op('+', width)).fn('s')
	h := width.op('*', width).op('-', k(2))
	qp := g.op('*', g).op('+', alpha.op('*', g)).op('+', k(1))
	gm := g.op('-', k(1))
	qm := gm.op('*', gm).op('+', width.op('*', width).op('/', k(2).op('+', alpha)).op('*', g))
	two := k(2).op('*', g)
	angle := k(2).op('/', width).op('*', width.op('a', two.op('+', alpha)).op('+', width.op('a', two.op('-', alpha))))
	logRatio := qp.fn('l').op('-', qm.fn('l'))
	i0 := angle.op('-', logRatio.op('/', alpha)).op('/', k(4))
	i2 := angle.op('+', logRatio.op('/', alpha)).op('/', k(4))
	aw := alpha.op('*', width)
	i1 := aw.op('a', two.op('*', g).op('+', h)).op('/', aw)
	u := k(2).fn('n').op('*', g).op('/', den)
	v := e.op('*', e).op('+', g.op('*', g)).op('/', den)
	minus, plus := e.op('-', g), e.op('+', g)
	edge := k(0)
	if math.Abs(minus.v) > 0 {
		abs := minus
		if !(minus.v > 0) {
			abs = minus.fn('n')
		}
		edge = minus.op('*', minus).op('*', abs.fn('l'))
	}
	logs := plus.op('*', plus).op('*', plus.fn('l')).op('-', edge).op('/', k(2).op('*', e).op('*', den)).
		op('-', g.op('/', k(2).op('*', den)).op('*', qp.fn('l').op('+', qm.fn('l'))))
	eh := e.op('*', e).op('+', h.op('*', k(0.5)))
	integral := logs.op('-', v.op('*', i2)).op('-', u.op('*', eh).op('*', i1)).
		op('+', k(1).op('-', v.op('*', e.op('*', e).op('+', h))).op('*', i0))
	re = eps.op('+', k(2/math.Pi).op('*', strength).op('*', integral))
	im = k(0)
	if energy.v > eg.v {
		d := energy.op('-', eg).op('/', e0)
		im = strength.op('*', d).op('*', d).op('/', den.op('*', e))
	}
	return re, im
}

var (
	drudeSpec = &uspec{
		names: []string{"omega", "eps_inf", "omega_p", "gamma"}, bounded: []bool{true, false, true, true},
		plain: func(x []float64) ([]float64, error) {
			v, e := Drude(x[0], x[1], x[2], x[3])
			return []float64{v.Re, v.Im}, e
		},
		grad: func(x []float64) [][]float64 {
			w, eps, p, gamma := jetVar(x[0], 4, 0), jetVar(x[1], 4, 1), jetVar(x[2], 4, 2), jetVar(x[3], 4, 3)
			den := w.op('*', w).op('+', gamma.op('*', gamma))
			re := eps.op('-', p.op('*', p).op('/', den))
			im := p.op('*', p).op('*', gamma).op('/', w.op('*', den))
			return [][]float64{re.g, im.g}
		},
		// omega = gamma is the Smith seam.
		seam: func(x, u []float64, w *Warning, sd func([]float64) (float64, error)) *Warning {
			if s, err := sd([]float64{1, 0, 0, -1}); w == nil && err == nil && s > 0 && math.Abs(x[0]-x[3]) <= 2*s {
				return near("omega - gamma")
			}
			return w
		},
	}
	taucLorentzSpec = &uspec{
		names: []string{"energy", "eps_inf", "a", "e0", "c", "eg"}, bounded: []bool{true, false, true, true, true, true},
		plain: func(x []float64) ([]float64, error) {
			v, e := TaucLorentz(x[0], x[1], x[2], x[3], x[4], x[5])
			return []float64{v.Re, v.Im}, e
		},
		grad: func(x []float64) [][]float64 {
			re, im := taucGradient(x)
			return [][]float64{re.g, im.g}
		},
		// energy = eg is the band-edge seam; c = 2 e0 ends the domain.
		seam: func(x, u []float64, w *Warning, sd func([]float64) (float64, error)) *Warning {
			if s, err := sd([]float64{1, 0, 0, 0, 0, -1}); w == nil && err == nil && s > 0 && math.Abs(x[0]-x[5]) <= 2*s {
				w = near("energy - eg")
			}
			if s, err := sd([]float64{0, 0, 0, -2, 1, 0}); w == nil && err == nil && s > 0 && 2*x[3]-x[4] <= 2*s {
				w = near("c - 2 e0")
			}
			return w
		},
	}
)

// DrudeU propagates measured omega, epsInf, omegaP and gamma into the real and imaginary parts.
// It warns when omega-gamma is within two standard deviations of the seam.
func DrudeU(omega, epsInf, omegaP, gamma Measured) (ComplexU, error) {
	f, err := drudeSpec.measured(omega, epsInf, omegaP, gamma)
	if err != nil {
		return ComplexU{}, err
	}
	return ComplexU{f[0].Field(), f[1].Field()}, nil
}

// DrudePropagate propagates values [omega, eps_inf, omega_p, gamma] with an optional correlation matrix.
func DrudePropagate(values, stdDev []float64, correlation [][]float64) (ComplexPropagated, error) {
	f, err := drudeSpec.run(values, stdDev, correlation, true)
	if err != nil {
		return ComplexPropagated{}, err
	}
	return ComplexPropagated{f[0], f[1]}, nil
}

// TaucLorentzU propagates measured energy, epsInf, a, e0, c and eg into the real and imaginary parts.
func TaucLorentzU(energy, epsInf, a, e0, c, eg Measured) (ComplexU, error) {
	f, err := taucLorentzSpec.measured(energy, epsInf, a, e0, c, eg)
	if err != nil {
		return ComplexU{}, err
	}
	return ComplexU{f[0].Field(), f[1].Field()}, nil
}

// TaucLorentzPropagate propagates values [energy, eps_inf, a, e0, c, eg] with an optional correlation matrix.
func TaucLorentzPropagate(values, stdDev []float64, correlation [][]float64) (ComplexPropagated, error) {
	f, err := taucLorentzSpec.run(values, stdDev, correlation, true)
	if err != nil {
		return ComplexPropagated{}, err
	}
	return ComplexPropagated{f[0], f[1]}, nil
}
