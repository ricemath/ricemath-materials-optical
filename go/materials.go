package materialsoptical

// Material holds paper coefficients for a refractiveindex.info formula and its wavelength range.
// RefractiveIndex reports InvalidInputError for wavelengths outside RangeUm or invalid coefficients.
type Material struct {
	// Name is the exact lookup name.
	Name string
	// Formula is the refractiveindex.info formula number (1 to 9).
	Formula uint8
	// Coefficients lists C1, C2, ... in the formula units.
	Coefficients []float64
	// RangeUm is the inclusive wavelength range in micrometres.
	RangeUm [2]float64
	// References identifies the paper reporting the coefficients.
	References string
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
	m.Coefficients = append([]float64(nil), m.Coefficients...)
	return &m
}

// Find returns a formula record by exact name, or nil if absent. RangeUm uses
// micrometres. Returned records may be edited without changing the built-in data.
func Find(name string) *Material {
	for i := range materials {
		if materials[i].Name == name {
			return NewMaterial(i)
		}
	}
	return nil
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
