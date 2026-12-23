package materialsoptical

import "math"

// PropagatedField is one output of a multi-output call: a propagated result,
// or Err when no finite slope exists for that output.
type PropagatedField struct {
	Propagated
	Err error
}

// Field converts the result to the value form used by the U calls.
func (p PropagatedField) Field() Field {
	if p.Err != nil {
		return Field{Uncertain: Uncertain{Value: math.NaN(), StdDev: math.NaN()}, Err: p.Err}
	}
	return Field{Uncertain: p.Output}
}

// ComplexU holds the two parts of a complex result with value uncertainty.
type ComplexU struct{ Re, Im Field }

// ComplexPropagated holds the two parts of a complex result with gradients.
type ComplexPropagated struct{ Re, Im PropagatedField }

// DerivativeU holds n, dn and d2n with value uncertainty.
type DerivativeU struct{ N, Dn, D2n Field }

// DerivativePropagated holds n, dn and d2n with gradients.
type DerivativePropagated struct{ N, Dn, D2n PropagatedField }

// uspec describes one uncertain call: input names, bounded inputs, the plain
// nominal call, the gradients and an optional seam test.
type uspec struct {
	names   []string
	bounded []bool
	plain   func(x []float64) ([]float64, error)
	grad    func(x []float64) [][]float64
	// seam may replace the warning; sd(g) is the standard deviation of the
	// linear combination g of the inputs.
	seam func(x, u []float64, w *Warning, sd func(g []float64) (float64, error)) *Warning
}

// run checks the inputs as the Rust model does, calls the plain function and
// propagates each output. full also rejects an unavailable slope of an exact input.
func (s *uspec) run(v, u []float64, r [][]float64, full bool) ([]PropagatedField, error) {
	if len(v) != len(s.names) || len(u) != len(s.names) {
		return nil, &BadCorrelationError{"size differs from the inputs"}
	}
	l, err := cholesky(u, s.names, r)
	if err != nil {
		return nil, err
	}
	vals, err := s.plain(v)
	if err != nil {
		return nil, err
	}
	w := Limits(v, u, s.names, s.bounded)
	if s.seam != nil {
		w = s.seam(v, u, w, func(g []float64) (float64, error) { return stdDevOf(g, u, s.names, l) })
	}
	grads := s.grad(v)
	out := make([]PropagatedField, len(vals))
	failed := 0
	for i, val := range vals {
		out[i] = PropagatedField{Propagated: Propagated{Output: Uncertain{Value: val, Warning: w}, Gradient: append([]float64(nil), grads[i]...)}}
		if full {
			for k, g := range grads[i] {
				if math.IsNaN(g) || math.IsInf(g, 0) {
					out[i].Err = &UnavailableError{s.names[k]}
					break
				}
			}
		}
		if out[i].Err == nil {
			out[i].Output.StdDev, out[i].Err = stdDevOf(grads[i], u, s.names, l)
		}
		if out[i].Err != nil {
			failed++
		}
	}
	if failed == len(vals) {
		if len(vals) == 1 {
			return nil, out[0].Err
		}
		return nil, &UnavailableError{"all output slopes are unavailable"}
	}
	return out, nil
}

// measured splits independent measurements and runs the call.
func (s *uspec) measured(ms ...Measured) ([]PropagatedField, error) {
	v, u := make([]float64, len(ms)), make([]float64, len(ms))
	for i, m := range ms {
		v[i], u[i] = m.Value, m.StdDev
	}
	return s.run(v, u, nil, false)
}

// first returns the first output, or the zero value without outputs.
func first(f []PropagatedField) Propagated {
	if len(f) == 0 {
		return Propagated{}
	}
	return f[0].Propagated
}

// jet is a value with its gradient, for forward differentiation.
type jet struct {
	v float64
	g []float64
}

// jetVar returns input i of n inputs with value v; i < 0 gives a constant.
func jetVar(v float64, n, i int) jet {
	j := jet{v, make([]float64, n)}
	if i >= 0 {
		j.g[i] = 1
	}
	return j
}

// op applies '+', '-', '*', '/' or 'a' (atan2(a, b)) with the same slope rules as Rust.
func (a jet) op(k byte, b jet) jet {
	r := jet{g: make([]float64, len(a.g))}
	den := a.v*a.v + b.v*b.v
	switch k {
	case '+':
		r.v = a.v + b.v
	case '-':
		r.v = a.v - b.v
	case '*':
		r.v = a.v * b.v
	case '/':
		r.v = a.v / b.v
	default:
		r.v = math.Atan2(a.v, b.v)
	}
	for i := range r.g {
		switch k {
		case '+':
			r.g[i] = a.g[i] + b.g[i]
		case '-':
			r.g[i] = a.g[i] - b.g[i]
		case '*':
			r.g[i] = float64(a.g[i]*b.v) + float64(a.v*b.g[i])
		case '/':
			r.g[i] = (float64(a.g[i]*b.v) - float64(a.v*b.g[i])) / (b.v * b.v)
		default:
			r.g[i] = (float64(b.v*a.g[i]) - float64(a.v*b.g[i])) / den
		}
	}
	return r
}

// fn applies 'n' (negate), 's' (square root) or 'l' (natural log).
func (a jet) fn(k byte) jet {
	r := jet{g: make([]float64, len(a.g))}
	slope := -1.0
	switch k {
	case 's':
		r.v = math.Sqrt(a.v)
		slope = 0.5 / r.v
	case 'l':
		r.v = math.Log(a.v)
		slope = 1 / a.v
	default:
		r.v = -a.v
	}
	for i, g := range a.g {
		if k == 'n' {
			r.g[i] = -g
		} else if math.Abs(g) > 0 {
			r.g[i] = g * slope
		}
	}
	return r
}
