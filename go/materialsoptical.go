package materialsoptical

// Version is the library version, matching the Rust crate.
const Version = "0.1.1"

// Float is the supported floating-point precision of optical calculations.
type Float interface{ ~float32 | ~float64 }
