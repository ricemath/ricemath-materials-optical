package materialsoptical

import "math"

// BrendelBormann returns dimensionless permittivity 1-f0*omegaP²/(omega*(omega+i*gamma0))+sum chi.
// For each [f,w,g,s], chi=i*sqrt(pi)*f*omegaP²*(wF((a-w)/(sqrt(2)*s))+
// wF((a+w)/(sqrt(2)*s)))/(2*sqrt(2)*a*s), a=sqrt(omega²+i*omega*g),
// and wF is the Faddeeva function. Frequencies share one unit.
// InvalidInputError names the first invalid argument: omega and s must be
// positive; omegaP, f0, gamma0, w, g nonnegative; all values finite.
// Oscillator errors name oscillators. NoValueError means a nonfinite result.
func BrendelBormann[T Float](omega, omegaP, f0, gamma0 T, oscillators [][4]T) (Complex[T], error) {
	for _, v := range []struct {
		name string
		v    T
		r    rule
	}{{"omega", omega, positive}, {"omega_p", omegaP, nonNegative}, {"f0", f0, nonNegative}, {"gamma0", gamma0, nonNegative}} {
		if err := check(v.name, v.v, v.r); err != nil {
			return Complex[T]{}, err
		}
	}
	if err := checkRows[T]("oscillators", oscillators, []rule{finiteRule, nonNegative, nonNegative, positive}); err != nil {
		return Complex[T]{}, err
	}
	eps := ComplexReal(T(1))
	if f0 > 0 && omegaP > 0 {
		eps = eps.sub(ComplexReal(f0 * omegaP * omegaP).div(NewComplex(omega*omega, omega*gamma0)))
	}
	for _, row := range oscillators {
		f, resonance, damping, sigma := row[0], row[1], row[2], row[3]
		if abs(f) <= 0 || abs(omegaP) <= 0 {
			continue
		}
		real, imag := omega*omega, omega*damping
		ar := sqrt(T(hypot(real, imag)*T(0.5)) + T(real*T(0.5)))
		a := NewComplex(ar, imag/(2*ar))
		width := sqrt(T(2)) * sigma
		minus, plus := NewComplex((a.Re-resonance)/width, a.Im/width), NewComplex((a.Re+resonance)/width, a.Im/width)
		prefactor := NewComplex(T(0), sqrt(fromF64[T](math.Pi))*f*omegaP*omegaP/(2*width)).div(a)
		eps = eps.add(prefactor.mul(faddeeva(minus).add(faddeeva(plus))))
	}
	if err := finite(eps.Re); err != nil {
		return Complex[T]{}, err
	}
	if err := finite(eps.Im); err != nil {
		return Complex[T]{}, err
	}
	return eps, nil
}

// Upper half-plane: 24-level Laplace fraction beyond |z|=12; otherwise
// shifted Gaussian Cauchy integral at -1.5i, spacing 0.2, paired through |t|=10.
func faddeeva[T Float](z Complex[T]) Complex[T] {
	if abs(z.Re) <= 0 && abs(z.Im) <= 0 {
		return ComplexReal(T(1))
	}
	pi := fromF64[T](math.Pi)
	if z.Abs() > fromF64[T](12) {
		tail := ComplexReal(T(0))
		for n := 24; n >= 1; n-- {
			tail = ComplexReal(fromF64[T](float64(n)) * T(0.5)).div(z.sub(tail))
		}
		return NewComplex(T(0), T(1)/sqrt(pi)).div(z.sub(tail))
	}
	shift, step := fromF64[T](1.5), fromF64[T](0.2)
	base := NewComplex(z.Re, z.Im+shift)
	sum := ComplexReal(exp(shift * shift)).div(base)
	for n := 1; n <= 50; n++ {
		t := fromF64[T](float64(n)) * step
		weight := exp(T(shift*shift) - T(t*t))
		phase := 2 * t * shift
		numerator := NewComplex(weight*cos(phase), weight*sin(phase))
		sum = sum.add(numerator.div(base.sub(ComplexReal(t)))).add(numerator.Conj().div(base.add(ComplexReal(t))))
	}
	return NewComplex(-sum.Im, sum.Re).Scale(step / pi)
}
