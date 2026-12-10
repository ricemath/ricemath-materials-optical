// Package materialsoptical calculates the optical dispersion of materials.
// It is a port of the Rust crate ricemath-materials-optical of this repository.
//
// The package calculates the refractive index n and the extinction
// coefficient k from dispersion formulas (Cauchy, Sellmeier, Conrady,
// Herzberger, gas, polynomial and others) and from permittivity models
// (Drude, Lorentz, Drude-Lorentz, Tauc-Lorentz and Brendel-Bormann).
// It also gives derivatives, group index, dispersion parameters, unit
// conversions, interpolation of tabulated data and 13 built-in material
// records. The loader functions [ParseFormula] and [ParseTabulated] read
// refractiveindex.info YAML text.
//
// The package is pure Go. It uses the standard library only and needs
// no cgo and no other module.
//
// # Types
//
// The type set [Float] holds float32 and float64, and named types of them.
// [Complex] holds a complex value with the fields Re and Im.
// [FormulaEntry] and [Material] hold material records.
// Wavelengths use the unit of the coefficients (normally micrometres).
//
// # Errors
//
// A function that can fail returns a value and an error.
// Check the error before you use the value.
// Use errors.Is with [ErrInvalidInput] or [ErrNoValue] to classify an error.
// Use errors.As with [InvalidInputError] or [NoValueError] to read the details.
//
// # Examples
//
// The examples in the file example_test.go show the use of the package.
// The file README.md of the module shows a complete program.
package materialsoptical
