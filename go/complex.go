package materialsoptical

// Complex is Re+i Im, in the caller’s unit; construction has no errors.
// With exp(-i omega t), absorbing permittivity has positive Im.
type Complex[T Float] struct{ Re, Im T }

// NewComplex returns re+i im in the parts’ unit; no validation or errors.
func NewComplex[T Float](re, im T) Complex[T] { return Complex[T]{re, im} }

// ComplexReal returns re+i0 in re’s unit; no validation or errors.
func ComplexReal[T Float](re T) Complex[T] { return NewComplex(re, T(0)) }

// Conj returns Re-i Im in the same unit; no errors.
func (z Complex[T]) Conj() Complex[T] { return NewComplex(z.Re, -z.Im) }

// NormSqr returns Re²+Im² in squared units; overflow is IEEE infinity, no errors.
func (z Complex[T]) NormSqr() T { return T(z.Re*z.Re) + T(z.Im*z.Im) }

// Abs returns hypot(Re,Im) in the same unit; no errors.
func (z Complex[T]) Abs() T { return hypot(z.Re, z.Im) }

// Scale returns (Re*s,Im*s) in the product unit; no errors.
func (z Complex[T]) Scale(s T) Complex[T] { return NewComplex(z.Re*s, z.Im*s) }

// IsFinite reports whether both parts are finite; dimensionless, no errors.
func (z Complex[T]) IsFinite() bool              { return isFinite(z.Re) && isFinite(z.Im) }
func (z Complex[T]) add(q Complex[T]) Complex[T] { return NewComplex(z.Re+q.Re, z.Im+q.Im) }
func (z Complex[T]) sub(q Complex[T]) Complex[T] { return NewComplex(z.Re-q.Re, z.Im-q.Im) }
func (z Complex[T]) neg() Complex[T]             { return NewComplex(-z.Re, -z.Im) }
func (z Complex[T]) mul(q Complex[T]) Complex[T] {
	return NewComplex(T(z.Re*q.Re)-T(z.Im*q.Im), T(z.Re*q.Im)+T(z.Im*q.Re))
}

func (z Complex[T]) div(q Complex[T]) Complex[T] {
	if abs(q.Re) >= abs(q.Im) {
		r := q.Im / q.Re
		d := q.Re + T(q.Im*r)
		return NewComplex((z.Re+T(z.Im*r))/d, (z.Im-T(z.Re*r))/d)
	}
	r := q.Re / q.Im
	d := T(q.Re*r) + q.Im
	return NewComplex((T(z.Re*r)+z.Im)/d, (T(z.Im*r)-z.Re)/d)
}
