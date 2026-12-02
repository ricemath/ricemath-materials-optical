// Package materialsoptical provides optical dispersion of materials, porting
// this repository's Rust crate ricemath-materials-optical.
// Wavelengths use the coefficient unit (micrometres for refractiveindex.info
// and built-in records); frequencies of a permittivity model use any one unit.
package materialsoptical

// Version is the library version, matching the Rust crate.
const Version = "0.1.0"

// Float is the supported floating-point precision of optical calculations.
type Float interface{ ~float32 | ~float64 }
