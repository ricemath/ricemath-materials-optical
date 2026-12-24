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

// unary builds the spec of a one-input function with the slope g(x).
func unary(name string, f func(float64) (float64, error), g func(float64) float64) *uspec {
	return &uspec{
		names: []string{name}, bounded: []bool{true},
		plain: func(x []float64) ([]float64, error) { v, e := f(x[0]); return []float64{v}, e },
		grad:  func(x []float64) [][]float64 { return [][]float64{{g(x[0])}} },
	}
}

var (
	absorptionSpec = &uspec{
		names: []string{"k", "lambda"}, bounded: []bool{true, true},
		plain: func(x []float64) ([]float64, error) {
			v, e := AbsorptionCoefficient(x[0], x[1])
			return []float64{v}, e
		},
		grad: func(x []float64) [][]float64 {
			return [][]float64{{4 * math.Pi / x[1], -4 * math.Pi * x[0] / (x[1] * x[1])}}
		},
	}
	extinctionSpec = &uspec{
		names: []string{"alpha", "lambda"}, bounded: []bool{true, true},
		plain: func(x []float64) ([]float64, error) {
			v, e := ExtinctionCoefficient(x[0], x[1])
			return []float64{v}, e
		},
		grad: func(x []float64) [][]float64 { return [][]float64{{x[1] / (4 * math.Pi), x[0] / (4 * math.Pi)}} },
	}
	photonEnergySpec  = unary("lambda_um", PhotonEnergyEv[float64], func(x float64) float64 { return -hcEvUm / x / x })
	wavelengthSpec    = unary("energy_ev", WavelengthUm[float64], func(x float64) float64 { return -hcEvUm / x / x })
	wavenumberSpec    = unary("lambda_um", WavenumberPerCm[float64], func(x float64) float64 { return -10000 / x / x })
	fromWavenumSpec   = unary("wavenumber_per_cm", WavelengthFromWavenumberUm[float64], func(x float64) float64 { return -10000 / x / x })
	frequencySpec     = unary("lambda_um", FrequencyThz[float64], func(x float64) float64 { return -cUmThz / x / x })
	fromFrequencySpec = unary("frequency_thz", WavelengthFromFrequencyUm[float64], func(x float64) float64 { return -cUmThz / x / x })
	nkSpec            = &uspec{
		names: []string{"eps.re", "eps.im"}, bounded: []bool{false, true},
		plain: func(x []float64) ([]float64, error) {
			v, e := NkFromPermittivity(Complex[float64]{Re: x[0], Im: x[1]})
			return []float64{v.Re, v.Im}, e
		},
		grad: func(x []float64) [][]float64 {
			v, _ := NkFromPermittivity(Complex[float64]{Re: x[0], Im: x[1]})
			s := 0.5 / math.Hypot(x[0], x[1])
			return [][]float64{{v.Re * s, v.Im * s}, {-v.Im * s, v.Re * s}}
		},
	}
	permittivitySpec  = &uspec{
		names: []string{"n", "k"}, bounded: []bool{true, true},
		plain: func(x []float64) ([]float64, error) {
			v, e := PermittivityFromNk(x[0], x[1])
			return []float64{v.Re, v.Im}, e
		},
		grad: func(x []float64) [][]float64 { return [][]float64{{2 * x[0], -2 * x[1]}, {2 * x[1], 2 * x[0]}} },
	}
)

// AbsorptionCoefficientU propagates independent measured k and lambda.
func AbsorptionCoefficientU(k, lambda Measured) (Uncertain, error) {
	f, err := absorptionSpec.measured(k, lambda)
	return first(f).Output, err
}

// AbsorptionCoefficientPropagate propagates values [k, lambda], their standard
// deviations and an optional correlation matrix, and returns both partials.
func AbsorptionCoefficientPropagate(values, stdDev []float64, correlation [][]float64) (Propagated, error) {
	f, err := absorptionSpec.run(values, stdDev, correlation, true)
	return first(f), err
}

// ExtinctionCoefficientU propagates independent measured alpha and lambda.
func ExtinctionCoefficientU(alpha, lambda Measured) (Uncertain, error) {
	f, err := extinctionSpec.measured(alpha, lambda)
	return first(f).Output, err
}

// ExtinctionCoefficientPropagate propagates values [alpha, lambda] with an optional correlation matrix.
func ExtinctionCoefficientPropagate(values, stdDev []float64, correlation [][]float64) (Propagated, error) {
	f, err := extinctionSpec.run(values, stdDev, correlation, true)
	return first(f), err
}

// PhotonEnergyEvU propagates a measured wavelength in um.
func PhotonEnergyEvU(lambdaUm Measured) (Uncertain, error) {
	f, err := photonEnergySpec.measured(lambdaUm)
	return first(f).Output, err
}

// PhotonEnergyEvPropagate propagates values [lambda_um] with an optional correlation matrix.
func PhotonEnergyEvPropagate(values, stdDev []float64, correlation [][]float64) (Propagated, error) {
	f, err := photonEnergySpec.run(values, stdDev, correlation, true)
	return first(f), err
}

// WavelengthUmU propagates a measured energy in eV.
func WavelengthUmU(energyEv Measured) (Uncertain, error) {
	f, err := wavelengthSpec.measured(energyEv)
	return first(f).Output, err
}

// WavelengthUmPropagate propagates values [energy_ev] with an optional correlation matrix.
func WavelengthUmPropagate(values, stdDev []float64, correlation [][]float64) (Propagated, error) {
	f, err := wavelengthSpec.run(values, stdDev, correlation, true)
	return first(f), err
}

// WavenumberPerCmU propagates a measured wavelength in um.
func WavenumberPerCmU(lambdaUm Measured) (Uncertain, error) {
	f, err := wavenumberSpec.measured(lambdaUm)
	return first(f).Output, err
}

// WavenumberPerCmPropagate propagates values [lambda_um] with an optional correlation matrix.
func WavenumberPerCmPropagate(values, stdDev []float64, correlation [][]float64) (Propagated, error) {
	f, err := wavenumberSpec.run(values, stdDev, correlation, true)
	return first(f), err
}

// WavelengthFromWavenumberUmU propagates a measured wavenumber in 1/cm.
func WavelengthFromWavenumberUmU(wavenumberPerCm Measured) (Uncertain, error) {
	f, err := fromWavenumSpec.measured(wavenumberPerCm)
	return first(f).Output, err
}

// WavelengthFromWavenumberUmPropagate propagates values [wavenumber_per_cm] with an optional correlation matrix.
func WavelengthFromWavenumberUmPropagate(values, stdDev []float64, correlation [][]float64) (Propagated, error) {
	f, err := fromWavenumSpec.run(values, stdDev, correlation, true)
	return first(f), err
}

// FrequencyThzU propagates a measured wavelength in um.
func FrequencyThzU(lambdaUm Measured) (Uncertain, error) {
	f, err := frequencySpec.measured(lambdaUm)
	return first(f).Output, err
}

// FrequencyThzPropagate propagates values [lambda_um] with an optional correlation matrix.
func FrequencyThzPropagate(values, stdDev []float64, correlation [][]float64) (Propagated, error) {
	f, err := frequencySpec.run(values, stdDev, correlation, true)
	return first(f), err
}

// WavelengthFromFrequencyUmU propagates a measured frequency in THz.
func WavelengthFromFrequencyUmU(frequencyThz Measured) (Uncertain, error) {
	f, err := fromFrequencySpec.measured(frequencyThz)
	return first(f).Output, err
}

// WavelengthFromFrequencyUmPropagate propagates values [frequency_thz] with an optional correlation matrix.
func WavelengthFromFrequencyUmPropagate(values, stdDev []float64, correlation [][]float64) (Propagated, error) {
	f, err := fromFrequencySpec.run(values, stdDev, correlation, true)
	return first(f), err
}

// NkFromPermittivityU propagates measured eps.re and eps.im into n and k.
func NkFromPermittivityU(epsRe, epsIm Measured) (ComplexU, error) {
	f, err := nkSpec.measured(epsRe, epsIm)
	if err != nil {
		return ComplexU{}, err
	}
	return ComplexU{f[0].Field(), f[1].Field()}, nil
}

// NkFromPermittivityPropagate propagates values [eps.re, eps.im] with an optional correlation matrix.
func NkFromPermittivityPropagate(values, stdDev []float64, correlation [][]float64) (ComplexPropagated, error) {
	f, err := nkSpec.run(values, stdDev, correlation, true)
	if err != nil {
		return ComplexPropagated{}, err
	}
	return ComplexPropagated{f[0], f[1]}, nil
}

// PermittivityFromNkU propagates measured n and k into the real and imaginary parts.
func PermittivityFromNkU(n, k Measured) (ComplexU, error) {
	f, err := permittivitySpec.measured(n, k)
	if err != nil {
		return ComplexU{}, err
	}
	return ComplexU{f[0].Field(), f[1].Field()}, nil
}

// PermittivityFromNkPropagate propagates values [n, k] with an optional correlation matrix.
func PermittivityFromNkPropagate(values, stdDev []float64, correlation [][]float64) (ComplexPropagated, error) {
	f, err := permittivitySpec.run(values, stdDev, correlation, true)
	if err != nil {
		return ComplexPropagated{}, err
	}
	return ComplexPropagated{f[0], f[1]}, nil
}
