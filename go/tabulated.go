package materialsoptical

import "math"

// InterpolateNk linearly interpolates n+i*k at lambda in the wavelength unit of
// table rows [wavelength,n,k], using FMA. InvalidInputError names lambda for a
// nonpositive, nonfinite, or exterior wavelength, or table for invalid rows,
// fewer than two rows, or wavelengths that do not increase strictly.
func InterpolateNk[T Float](lambda T, table [][3]T) (Complex[T], error) {
	if err := check("lambda", lambda, positive); err != nil {
		return Complex[T]{}, err
	}
	if err := checkRows[T]("table", table, []rule{positive, nonNegative, nonNegative}); err != nil {
		return Complex[T]{}, err
	}
	if len(table) < 2 {
		return Complex[T]{}, &InvalidInputError{Name: "table", Reason: "needs at least 2 rows"}
	}
	for i := 1; i < len(table); i++ {
		if table[i-1][0] >= table[i][0] {
			return Complex[T]{}, &InvalidInputError{Name: "table", Reason: "the wavelengths must increase strictly"}
		}
	}
	last := table[len(table)-1]
	if lambda < table[0][0] || lambda > last[0] {
		return Complex[T]{}, &InvalidInputError{Name: "lambda", Reason: "must be inside the wavelength range of the table"}
	}
	if lambda >= last[0] {
		return NewComplex(last[1], last[2]), nil
	}
	for i := 1; i < len(table); i++ {
		a, b := table[i-1], table[i]
		if lambda < b[0] {
			t := (lambda - a[0]) / (b[0] - a[0])
			return NewComplex(fma(b[1]-a[1], t, a[1]), fma(b[2]-a[2], t, a[2])), nil
		}
	}
	return Complex[T]{}, &InvalidInputError{Name: "lambda", Reason: "must be inside the wavelength range of the table"}
}

// KkEps1 computes epsInf+(2/pi) PV integral x*eps2(x)/(x*x-energy*energy) dx.
// Rows [energy,eps2] describe piecewise-linear loss, zero outside the table;
// all energies use one unit and permittivity is dimensionless.
// InvalidInputError names energy (positive finite), eps_inf (finite), or table
// (positive finite increasing energies, nonnegative finite loss, at least two rows).
// NoValueError reports divergent endpoint loss or a nonfinite result.
func KkEps1[T Float](energy T, epsInf T, table [][2]T) (T, error) {
	if err := check("energy", energy, positive); err != nil {
		return 0, err
	}
	if err := check("eps_inf", epsInf, finiteRule); err != nil {
		return 0, err
	}
	if err := checkRows[T]("table", table, []rule{positive, nonNegative}); err != nil {
		return 0, err
	}
	if len(table) < 2 {
		return 0, &InvalidInputError{Name: "table", Reason: "needs at least 2 rows"}
	}
	for i := 1; i < len(table); i++ {
		if table[i-1][0] >= table[i][0] {
			return 0, &InvalidInputError{Name: "table", Reason: "the energies must increase strictly"}
		}
	}
	first, last := table[0], table[len(table)-1]
	if (abs(energy-first[0]) <= 0 && first[1] > 0) || (abs(energy-last[0]) <= 0 && last[1] > 0) {
		return 0, &NoValueError{Reason: "the endpoint integral diverges"}
	}
	allZero := true
	for _, r := range table {
		if abs(r[1]) > 0 {
			allZero = false
		}
	}
	if allZero {
		return epsInf, nil
	}
	sum, previous := last[1]-first[1], T(0)
	for i := 1; i < len(table); i++ {
		a, b := table[i-1], table[i]
		slope := (b[1] - a[1]) / (b[0] - a[0])
		edge := T(0)
		if abs(a[0]-first[0]) <= 0 {
			edge = -a[1]
		}
		sum += kkNode(energy, a[0], edge, previous-slope)
		previous = slope
	}
	sum += kkNode(energy, last[0], last[1], previous)
	y := fma(T(2)/T(math.Pi), sum, epsInf)
	return y, finite(y)
}

func kkNode[T Float](energy, x, loss, slope T) T {
	minus := T(loss+T(slope*(energy-x))) * T(0.5)
	plus := T(loss-T(slope*(x+energy))) * T(0.5)
	return kkLogTerm(minus, x-energy) + kkLogTerm(plus, x+energy)
}

func kkLogTerm[T Float](coefficient, argument T) T {
	if abs(coefficient) <= 0 {
		return 0
	}
	return coefficient * ln(abs(argument))
}
