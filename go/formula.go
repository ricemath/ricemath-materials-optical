package materialsoptical

// pairsOf returns the pairs (C2,C3),(C4,C5),... whose first value is not 0, in order.
func pairsOf[T Float](tail []T, store *[8][2]T) [][2]T {
	count := 0
	for i := 0; i+1 < len(tail); i += 2 {
		if abs(tail[i]) <= 0 && isFinite(tail[i+1]) {
			continue
		}
		store[count] = [2]T{tail[i], tail[i+1]}
		count++
	}
	return store[:count]
}

// Evaluate returns the refractive index of refractiveindex.info formula 1 to 9 from the coefficients C1, C2, ... (missing ones are zero) at lambda, in the unit of the coefficients. InvalidInputError names formula (not 1 to 9) or coefficients (more than 17), in that order; the model errors (lambda, a, terms, c, NoValueError) are returned unchanged.
func Evaluate[T Float](formula uint8, coefficients []T, lambda T) (T, error) {
	if formula < 1 || formula > 9 {
		return 0, &InvalidInputError{Name: "formula", Reason: "must be in 1 to 9"}
	}
	if len(coefficients) > 17 {
		return 0, &InvalidInputError{Name: "coefficients", Reason: "must have at most 17 entries"}
	}
	var c [17]T
	copy(c[:], coefficients)
	var store [8][2]T
	switch formula {
	case 4:
		return Formula4(lambda, c)
	case 7:
		return Herzberger(lambda, [6]T(c[:6]))
	case 8:
		return Retro(lambda, [4]T(c[:4]))
	case 9:
		return Exotic(lambda, [6]T(c[:6]))
	}
	terms := pairsOf(c[1:], &store)
	switch formula {
	case 1:
		return Sellmeier(lambda, c[0], terms)
	case 2:
		return Sellmeier2(lambda, c[0], terms)
	case 3:
		return Polynomial(lambda, c[0], terms)
	case 5:
		return Cauchy(lambda, c[0], terms)
	}
	return Gas(lambda, c[0], terms)
}
