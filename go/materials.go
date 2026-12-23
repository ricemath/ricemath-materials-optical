package materialsoptical

import (
	"math"
	"slices"
)

// Material holds formula coefficients and a micrometre range; RefractiveIndex checks both.
type Material struct {
	Name         string     // Exact lookup name.
	Formula      uint8      // Refractiveindex.info formula number (1 to 9).
	Coefficients []float64  // C1, C2, ... in the formula units.
	RangeUm      [2]float64 // Inclusive wavelength range in micrometres.
	References   string     // Paper reporting the coefficients.
}

// The 13 paper-coefficient records follow the Rust table without adding material data.
var materials = [...]Material{
	{Name: "fused_silica", Formula: 1, Coefficients: []float64{0.0, 0.6961663, 0.0684043, 0.4079426, 0.1162414, 0.8974794, 9.896161}, RangeUm: [2]float64{0.21, 6.7}, References: "I. H. Malitson. Interspecimen comparison of the refractive index of fused silica, J. Opt. Soc. Am. 55, 1205-1209 (1965)"},
	{Name: "sapphire_ordinary", Formula: 1, Coefficients: []float64{0.0, 1.4313493, 0.0726631, 0.65054713, 0.1193242, 5.3414021, 18.028251}, RangeUm: [2]float64{0.2, 5.0}, References: "I. H. Malitson and M. J. Dodge. Refractive index and birefringence of synthetic sapphire, J. Opt. Soc. Am. 62, 1405 (1972)"},
	{Name: "sapphire_extraordinary", Formula: 1, Coefficients: []float64{0.0, 1.5039759, 0.0740288, 0.55069141, 0.1216529, 6.5927379, 20.072248}, RangeUm: [2]float64{0.2, 5.0}, References: "I. H. Malitson and M. J. Dodge. Refractive index and birefringence of synthetic sapphire, J. Opt. Soc. Am. 62, 1405 (1972)"},
	{Name: "calcium_fluoride", Formula: 1, Coefficients: []float64{0.0, 0.5675888, 0.050263605, 0.4710914, 0.1003909, 3.8484723, 34.64904}, RangeUm: [2]float64{0.23, 9.7}, References: "I. H. Malitson. A redetermination of some optical properties of calcium fluoride, Appl. Opt. 2, 1103-1107 (1963)"},
	{Name: "barium_fluoride", Formula: 1, Coefficients: []float64{0.0, 0.643356, 0.057789, 0.506762, 0.10968, 3.8261, 46.3864}, RangeUm: [2]float64{0.27, 10.3}, References: "I. H. Malitson. Refractive properties of barium fluoride, J. Opt. Soc. Am. 54, 628-632 (1964)"},
	{Name: "magnesium_fluoride_ordinary", Formula: 1, Coefficients: []float64{0.0, 0.48755108, 0.04338408, 0.39875031, 0.09461442, 2.3120353, 23.793604}, RangeUm: [2]float64{0.2, 7.0}, References: "M. J. Dodge. Refractive properties of magnesium fluoride, Appl. Opt. 23, 1980-1985 (1984)"},
	{Name: "magnesium_fluoride_extraordinary", Formula: 1, Coefficients: []float64{0.0, 0.41344023, 0.03684262, 0.50497499, 0.09076162, 2.4904862, 23.771995}, RangeUm: [2]float64{0.2, 7.0}, References: "M. J. Dodge. Refractive properties of magnesium fluoride, Appl. Opt. 23, 1980-1985 (1984)"},
	{Name: "zinc_selenide", Formula: 1, Coefficients: []float64{0.0, 4.45813734, 0.200859853, 0.467216334, 0.391371166, 2.8956629, 47.1362108}, RangeUm: [2]float64{0.54, 18.2}, References: "J. Connolly, B. diBenedetto and R. Donadio. Specifications of Raytran material, Proc. SPIE 181, 141-144 (1979)"},
	{Name: "silicon", Formula: 1, Coefficients: []float64{0.0, 10.6684293, 0.301516485, 0.0030434748, 1.13475115, 1.54133408, 1104.0}, RangeUm: [2]float64{1.36, 11.0}, References: "C. D. Salzberg and J. J. Villa. Infrared refractive indexes of silicon, germanium and modified selenium glass, J. Opt. Soc. Am. 47, 244-246 (1957)"},
	{Name: "diamond", Formula: 1, Coefficients: []float64{0.0, 0.3306, 0.175, 4.3356, 0.106}, RangeUm: [2]float64{0.225, 0.644}, References: "F. Peter. Ueber Brechungsindizes und Absorptionskonstanten des Diamanten zwischen 644 und 226 mu, Z. Phys. 15, 358-368 (1923)"},
	{Name: "yttrium_aluminium_garnet", Formula: 2, Coefficients: []float64{0.0, 2.282, 0.01185, 3.27644, 282.734}, RangeUm: [2]float64{0.4, 5.0}, References: "D. E. Zelmon, D. L. Small and R. Page. Refractive-index measurements of undoped yttrium aluminum garnet from 0.4 to 5.0 um, Appl. Opt. 37, 4933-4935 (1998)"},
	{Name: "air_ciddor", Formula: 6, Coefficients: []float64{0.0, 0.05792105, 238.0185, 0.00167917, 57.362}, RangeUm: [2]float64{0.23, 1.69}, References: "P. E. Ciddor. Refractive index of air: new equations for the visible and near infrared, Appl. Opt. 35, 1566-1573 (1996)"},
	{Name: "air_peck_reeder", Formula: 6, Coefficients: []float64{8.06051e-05, 0.0248099, 132.274, 0.000174557, 39.32957}, RangeUm: [2]float64{0.23, 1.69}, References: "E. R. Peck and K. Reeder. Dispersion of air, J. Opt. Soc. Am. 62, 958-962 (1972)"},
}

// NewMaterial returns the indexed formula record with its micrometre range, or nil
// when index is outside [0,13). It returns a copy, including the coefficient slice.
func NewMaterial(index int) *Material {
	if index < 0 || index >= len(materials) {
		return nil
	}
	m := materials[index]
	m.Coefficients = slices.Clone(m.Coefficients)
	return &m
}

// Find returns an independent formula record by exact name (micrometre range), or nil.
func Find(name string) *Material {
	return NewMaterial(slices.IndexFunc(materials[:], func(m Material) bool { return m.Name == name }))
}

// RefractiveIndex evaluates the material formula at lambdaUm in micrometres.
// InvalidInputError names lambda_um for nonfinite or out-of-range wavelengths,
// coefficients for more than 17 entries, or the argument rejected by Evaluate.
// NoValueError reports a pole, an invalid model value, or a nonfinite result.
func RefractiveIndex[T Float](material *Material, lambdaUm T) (T, error) {
	if err := check("lambda_um", lambdaUm, finiteRule); err != nil {
		return 0, err
	}
	if !(material.RangeUm[0] <= float64(lambdaUm) && float64(lambdaUm) <= material.RangeUm[1]) {
		return 0, &InvalidInputError{Name: "lambda_um", Reason: "must be inside the material wavelength range"}
	}
	if len(material.Coefficients) > 17 {
		return 0, &InvalidInputError{Name: "coefficients", Reason: "must have at most 17 entries"}
	}
	var c [17]T
	for i, v := range material.Coefficients {
		c[i] = T(v)
	}
	return Evaluate(material.Formula, c[:len(material.Coefficients)], lambdaUm)
}

// materialSlope returns dn/dlambda at x (um) for the material formula, or NaN when it has none.
func materialSlope(m *Material, x, n float64) float64 {
	var c [17]float64
	copy(c[:], m.Coefficients)
	var terms [][2]float64
	for i := 1; i+1 < len(c); i += 2 {
		if math.Abs(c[i]) > 0 {
			terms = append(terms, [2]float64{c[i], c[i+1]})
		}
	}
	var d [3]float64
	var err error
	switch m.Formula {
	case 1, 2:
		derivative := 0.0
		for _, t := range terms {
			resonance, den := t[1], math.FMA(x, x, -t[1])
			if m.Formula == 1 {
				resonance, den = t[1]*t[1], (x-t[1])*(x+t[1])
			}
			derivative -= 2 * t[0] * x * resonance / (den * den)
		}
		return derivative / (2 * n)
	case 3:
		d, err = PolynomialDerivatives(x, c[0], terms)
	case 4:
		d, err = Formula4Derivatives(x, c)
	case 5:
		d, err = CauchyDerivatives(x, c[0], terms)
	case 6:
		d, err = GasDerivatives(x, c[0], terms)
	case 7:
		d, err = HerzbergerDerivatives(x, [6]float64(c[:6]))
	case 8:
		d, err = RetroDerivatives(x, [4]float64(c[:4]))
	default:
		d, err = ExoticDerivatives(x, [6]float64(c[:6]))
	}
	if err != nil {
		return math.NaN()
	}
	return d[1]
}

// refractiveIndexSpec returns the uncertain call of one material record.
func refractiveIndexSpec(m *Material) *uspec {
	return &uspec{
		names: []string{"lambda_um"}, bounded: []bool{false},
		plain: func(x []float64) ([]float64, error) { v, e := RefractiveIndex(m, x[0]); return []float64{v}, e },
		grad: func(x []float64) [][]float64 {
			n, _ := RefractiveIndex(m, x[0])
			return [][]float64{{materialSlope(m, x[0], n)}}
		},
		// The wavelength range ends are seams.
		seam: func(x, u []float64, _ *Warning, _ func([]float64) (float64, error)) *Warning {
			if u[0] > 0 && (x[0]-2*u[0] < m.RangeUm[0] || x[0]+2*u[0] > m.RangeUm[1]) {
				return near("lambda_um")
			}
			return nil
		},
	}
}

// RefractiveIndexU propagates a measured wavelength in um through the material formula.
// It warns when the two-standard-deviation interval leaves the material range.
func RefractiveIndexU(material *Material, lambdaUm Measured) (Uncertain, error) {
	f, err := refractiveIndexSpec(material).measured(lambdaUm)
	return first(f).Output, err
}

// RefractiveIndexPropagate propagates values [lambda_um] with an optional correlation matrix.
func RefractiveIndexPropagate(material *Material, values, stdDev []float64, correlation [][]float64) (Propagated, error) {
	f, err := refractiveIndexSpec(material).run(values, stdDev, correlation, true)
	return first(f), err
}
