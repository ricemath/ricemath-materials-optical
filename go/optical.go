package materialsoptical

import "math"

const (
	cUmThz = 299.792458
	hcEvUm = 1.2398419843320025
)

// NkFromPermittivity returns n+ik=sqrt(eps) with n,k>=0, dimensionless. It checks eps.Re finite, then eps.Im finite and not negative (both named eps); InvalidInputError reports a broken rule, NoValueError a nonfinite result.
func NkFromPermittivity[T Float](eps Complex[T]) (Complex[T], error) {
	if e := check("eps", eps.Re, finiteRule); e != nil {
		return Complex[T]{}, e
	}
	if e := check("eps", eps.Im, nonNegative); e != nil {
		return Complex[T]{}, e
	}
	m := hypot(eps.Re, eps.Im)
	if abs(m) <= 0 {
		return NewComplex(T(0), T(0)), nil
	}
	var n, k T
	if eps.Re >= 0 {
		n = sqrt(T(m+eps.Re) * T(0.5))
		k = eps.Im / T(T(2)*n)
	} else {
		k = sqrt(T(m-eps.Re) * T(0.5))
		n = eps.Im / T(T(2)*k)
	}
	if e := finite(n); e != nil {
		return Complex[T]{}, e
	}
	return NewComplex(n, k), finite(k)
}

// PermittivityFromNk returns eps=(n+ik)^2, re=(n-k)(n+k), im=2nk, dimensionless. InvalidInputError names n or k (finite, not negative); NoValueError reports a nonfinite part.
func PermittivityFromNk[T Float](n T, k T) (Complex[T], error) {
	if e := checkArguments([]string{"n", "k"}, []T{n, k}, []rule{nonNegative, nonNegative}); e != nil {
		return Complex[T]{}, e
	}
	re, im := T(n-k)*T(n+k), T(T(2)*n)*k
	if e := finite(re); e != nil {
		return Complex[T]{}, e
	}
	return NewComplex(re, im), finite(im)
}

// unitFn checks both arguments, then returns the finite f(a, b).
func unitFn[T Float](names []string, rules []rule, a, b T, f func(a, b T) T) (T, error) {
	if e := checkArguments(names, []T{a, b}, rules); e != nil {
		return 0, e
	}
	v := f(a, b)
	return v, finite(v)
}

// oneArg checks a positive argument, then returns the finite f(x).
func oneArg[T Float](name string, x T, f func(T) T) (T, error) {
	if e := check(name, x, positive); e != nil {
		return 0, e
	}
	v := f(x)
	return v, finite(v)
}

// AbsorptionCoefficient returns alpha=4*pi*k/lambda, in the inverse unit of lambda. InvalidInputError names k (finite, not negative) or lambda (finite, positive); NoValueError reports a nonfinite result.
func AbsorptionCoefficient[T Float](k T, lambda T) (T, error) {
	return unitFn([]string{"k", "lambda"}, []rule{nonNegative, positive}, k, lambda, func(k, l T) T { return T(T(T(4)*T(math.Pi))*k) / l })
}

// ExtinctionCoefficient returns k=alpha*lambda/(4*pi), dimensionless. InvalidInputError names alpha (finite, not negative) or lambda (finite, positive); NoValueError reports a nonfinite result.
func ExtinctionCoefficient[T Float](alpha T, lambda T) (T, error) {
	return unitFn([]string{"alpha", "lambda"}, []rule{nonNegative, positive}, alpha, lambda, func(a, l T) T { return T(a*l) / T(T(4)*T(math.Pi)) })
}

// PhotonEnergyEv returns E=hc/(e*lambda) in eV for lambdaUm in um. InvalidInputError names lambda_um (finite, positive); NoValueError reports a nonfinite result.
func PhotonEnergyEv[T Float](lambdaUm T) (T, error) {
	return oneArg("lambda_um", lambdaUm, func(x T) T { return T(hcEvUm) / x })
}

// WavelengthUm returns lambda=hc/(e*E) in um for energyEv in eV. InvalidInputError names energy_ev (finite, positive); NoValueError reports a nonfinite result.
func WavelengthUm[T Float](energyEv T) (T, error) {
	return oneArg("energy_ev", energyEv, func(x T) T { return T(hcEvUm) / x })
}

// WavenumberPerCm returns 1e4/lambdaUm in 1/cm for lambdaUm in um. InvalidInputError names lambda_um (finite, positive); NoValueError reports a nonfinite result.
func WavenumberPerCm[T Float](lambdaUm T) (T, error) {
	return oneArg("lambda_um", lambdaUm, func(x T) T { return T(10000) / x })
}

// WavelengthFromWavenumberUm returns 1e4/wavenumberPerCm in um for a wavenumber in 1/cm. InvalidInputError names wavenumber_per_cm (finite, positive); NoValueError reports a nonfinite result.
func WavelengthFromWavenumberUm[T Float](wavenumberPerCm T) (T, error) {
	return oneArg("wavenumber_per_cm", wavenumberPerCm, func(x T) T { return T(10000) / x })
}

// FrequencyThz returns 299.792458/lambdaUm in THz for lambdaUm in um. InvalidInputError names lambda_um (finite, positive); NoValueError reports a nonfinite result.
func FrequencyThz[T Float](lambdaUm T) (T, error) {
	return oneArg("lambda_um", lambdaUm, func(x T) T { return T(cUmThz) / x })
}

// WavelengthFromFrequencyUm returns 299.792458/frequencyThz in um for a frequency in THz. InvalidInputError names frequency_thz (finite, positive); NoValueError reports a nonfinite result.
func WavelengthFromFrequencyUm[T Float](frequencyThz T) (T, error) {
	return oneArg("frequency_thz", frequencyThz, func(x T) T { return T(cUmThz) / x })
}
