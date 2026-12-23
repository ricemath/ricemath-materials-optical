package materialsoptical

import (
	"errors"
	"fmt"
	"math"
)

// Measured is a nominal number and its standard deviation in the same unit.
type Measured struct{ Value, StdDev float64 }

// NewMeasured checks the standard deviation and returns a measurement.
// The receiving model checks the nominal value.
func NewMeasured(value, stdDev float64) (Measured, error) {
	if !validStdDev(stdDev) {
		return Measured{}, &BadStdDevError{}
	}
	return Measured{Value: value, StdDev: stdDev}, nil
}

// Exact returns a measurement with zero standard deviation.
func Exact(value float64) Measured { return Measured{Value: value} }

func validStdDev(u float64) bool { return !math.IsNaN(u) && !math.IsInf(u, 0) && u >= 0 }

// Warning is a nonfatal qualification of a linear uncertainty estimate.
type Warning struct {
	// Kind is the category, "near_limit".
	Kind string
	// Input names the affected input.
	Input string
}

// String returns "near_limit: input".
func (w Warning) String() string { return w.Kind + ": " + w.Input }

func near(input string) *Warning { return &Warning{Kind: "near_limit", Input: input} }

// Uncertain is a nominal output and its propagated standard deviation.
type Uncertain struct {
	Value, StdDev float64
	// Warning is the first applicable warning in input order, or nil.
	Warning *Warning
}

// String formats the result and names any warning.
func (u Uncertain) String() string {
	s := fmt.Sprintf("%v +/- %v", u.Value, u.StdDev)
	if u.Warning != nil {
		s += " (warning: " + u.Warning.String() + ")"
	}
	return s
}

// Field is one output of a multi-output result. When Err is not nil the
// value and standard deviation are NaN.
type Field struct {
	Uncertain
	Err error
}

// Propagated is an output with all partial derivatives, in argument order.
type Propagated struct {
	Output   Uncertain
	Gradient []float64
}

// BadStdDevError reports a negative, infinite or NaN standard deviation.
type BadStdDevError struct{ Input string }

func (e *BadStdDevError) Error() string {
	if e.Input == "" {
		return "std_dev is negative, infinite or NaN"
	}
	return "std_dev of input `" + e.Input + "` is negative, infinite or NaN"
}

// BadCorrelationError reports an invalid correlation matrix.
type BadCorrelationError struct{ Reason string }

func (e *BadCorrelationError) Error() string { return "correlation matrix " + e.Reason }

// UnavailableError reports that no finite single linear uncertainty exists.
type UnavailableError struct{ Reason string }

func (e *UnavailableError) Error() string { return "unavailable: " + e.Reason }

func badMatrix() error {
	return &BadCorrelationError{"must be finite, symmetric, positive semidefinite, with diagonal 1"}
}

// corrEntry checks the pair r[i][j], r[j][i] and returns r[i][j].
func corrEntry(r [][]float64, i, j int) (float64, error) {
	n := len(r)
	if len(r[i]) != n || len(r[j]) != n {
		return 0, badMatrix()
	}
	a, b := r[i][j], r[j][i]
	if math.IsNaN(a) || math.IsInf(a, 0) || math.IsNaN(b) || math.IsInf(b, 0) ||
		a != b || (i == j && a != 1) {
		return 0, badMatrix()
	}
	return a, nil
}

// cholesky returns the lower factor of r (identity when r is nil), accepting
// rank-deficient positive semidefinite matrices.
func cholesky(u []float64, names []string, r [][]float64) ([][]float64, error) {
	n := len(u)
	if len(names) != n || (r != nil && len(r) != n) {
		return nil, badMatrix()
	}
	for i, s := range u {
		if !validStdDev(s) {
			return nil, &BadStdDevError{Input: names[i]}
		}
	}
	l := make([][]float64, n)
	for i := range l {
		l[i] = make([]float64, n)
	}
	tol := 32 * 0x1p-52
	for i := 0; i < n; i++ {
		for j := 0; j <= i; j++ {
			v := 0.0
			if i == j {
				v = 1
			}
			if r != nil {
				a, err := corrEntry(r, i, j)
				if err != nil {
					return nil, err
				}
				v = a
			}
			for k := 0; k < j; k++ {
				v -= l[i][k] * l[j][k]
			}
			switch {
			case i == j:
				if v < -tol {
					return nil, badMatrix()
				}
				l[i][j] = math.Sqrt(math.Max(v, 0))
			case l[j][j] > 0:
				l[i][j] = v / l[j][j]
			default:
				if math.Abs(v) > tol {
					return nil, badMatrix()
				}
			}
		}
	}
	return l, nil
}

// stdDevOf combines the gradient g with u and the factor l.
func stdDevOf(g, u []float64, names []string, l [][]float64) (float64, error) {
	n := len(u)
	w := make([]float64, n)
	for i := range g {
		if u[i] > 0 {
			if math.IsNaN(g[i]) || math.IsInf(g[i], 0) {
				return 0, &UnavailableError{names[i]}
			}
			w[i] = g[i] * u[i]
		}
	}
	sd := 0.0
	for j := 0; j < n; j++ {
		t := 0.0
		for i := j; i < n; i++ {
			t += l[i][j] * w[i]
		}
		sd = math.Hypot(sd, t)
	}
	if math.IsInf(sd, 0) || math.IsNaN(sd) {
		return 0, &UnavailableError{"input uncertainty overflows output std_dev"}
	}
	return sd, nil
}

// Propagate computes the first-order standard deviation
// sqrt(sum g[i] g[j] u[i] u[j] r[i][j]). A nil r means independent inputs.
// Inputs with zero standard deviation contribute nothing, even with an
// infinite partial derivative.
func Propagate(value float64, g, u []float64, names []string, r [][]float64, warning *Warning) (Propagated, error) {
	if len(g) != len(u) {
		return Propagated{}, &BadCorrelationError{"size differs from the gradient"}
	}
	l, err := cholesky(u, names, r)
	if err != nil {
		return Propagated{}, err
	}
	sd, err := stdDevOf(g, u, names, l)
	if err != nil {
		return Propagated{}, err
	}
	return Propagated{
		Output:   Uncertain{Value: value, StdDev: sd, Warning: warning},
		Gradient: append([]float64(nil), g...),
	}, nil
}

// Limits returns near_limit for the first bounded input with positive
// uncertainty whose two-standard-deviation interval reaches or crosses zero.
func Limits(v, u []float64, names []string, bounded []bool) *Warning {
	for i := range v {
		if bounded[i] && u[i] > 0 && v[i]-2*u[i] <= 0 {
			return near(names[i])
		}
	}
	return nil
}

// RangeWarning returns near_limit for the first input whose nominal value is
// inside [lo, hi] while its two-standard-deviation interval leaves it.
func RangeWarning(v, u, lo, hi []float64, names []string) *Warning {
	for i := range v {
		if u[i] > 0 && (v[i]-2*u[i] < lo[i] || v[i]+2*u[i] > hi[i]) {
			return near(names[i])
		}
	}
	return nil
}

// SeamOutput is one output that may lie near seams.
type SeamOutput struct {
	Value float64
	// Gradients holds the complete gradient for every combination of sides
	// of the nearby seams (one entry when no seam is near).
	Gradients [][]float64
	// Step is the largest output step across the nearby seams; 0 with no seam.
	Step float64
	// Reason names the seam, used in the jump explanation.
	Reason string
}

// Corner propagates one output near seams. It compares the complete
// gradient of every side combination and keeps the one with the largest
// standard deviation u. With step s <= 0.01 u the gradient is scaled by
// (u+s)/u, the standard deviation is u+s and near_limit is reported. A
// larger step is a jump and gives an UnavailableError.
func Corner(o SeamOutput, u []float64, names []string, r [][]float64) (Propagated, error) {
	if len(o.Gradients) == 0 {
		return Propagated{}, &UnavailableError{"no gradient"}
	}
	l, err := cholesky(u, names, r)
	if err != nil {
		return Propagated{}, err
	}
	best, bestSD := -1, 0.0
	for k, g := range o.Gradients {
		if len(g) != len(u) {
			return Propagated{}, &UnavailableError{"gradient size differs from inputs"}
		}
		sd, err := stdDevOf(g, u, names, l)
		if err != nil {
			return Propagated{}, err
		}
		if best < 0 || sd > bestSD {
			best, bestSD = k, sd
		}
	}
	grad := append([]float64(nil), o.Gradients[best]...)
	if o.Step == 0 && len(o.Gradients) == 1 {
		return Propagated{Output: Uncertain{Value: o.Value, StdDev: bestSD}, Gradient: grad}, nil
	}
	s := math.Abs(o.Step)
	if math.IsNaN(s) || math.IsInf(s, 0) || s > 0.01*bestSD {
		reason := "jump at seam"
		if o.Reason != "" {
			reason += " " + o.Reason
		}
		return Propagated{}, &UnavailableError{reason}
	}
	total := bestSD + s
	if bestSD > 0 && s > 0 {
		scale := total / bestSD
		for i := range grad {
			grad[i] *= scale
		}
	}
	name := ""
	if len(names) > 0 {
		name = names[0]
	}
	if o.Reason != "" {
		name = o.Reason
	}
	return Propagated{Output: Uncertain{Value: o.Value, StdDev: total, Warning: near(name)}, Gradient: grad}, nil
}

// Resolve classifies several outputs. A jump gives the field NaN values and
// an Err; the other fields stay available. When no field remains, it
// returns an UnavailableError.
func Resolve(outs []SeamOutput, u []float64, names []string, r [][]float64) ([]Field, error) {
	fields := make([]Field, len(outs))
	ok := 0
	for i, o := range outs {
		p, err := Corner(o, u, names, r)
		if err != nil {
			var ue *UnavailableError
			if !errors.As(err, &ue) {
				return nil, err
			}
			fields[i] = Field{Uncertain: Uncertain{Value: math.NaN(), StdDev: math.NaN()}, Err: err}
			continue
		}
		fields[i] = Field{Uncertain: p.Output}
		ok++
	}
	if ok == 0 {
		return fields, &UnavailableError{"no output has a finite linear uncertainty"}
	}
	return fields, nil
}
