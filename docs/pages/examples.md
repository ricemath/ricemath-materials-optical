# Worked examples

These examples show common optical calculations with the Rust crate and Python package.

## Check a glass at a laser wavelength

Find the built-in fused silica record and calculate its refractive index at 1.55 um.

```rust
use ricemath_materials_optical::{Error, find, refractive_index};
fn main() -> Result<(), Error> {
    let glass = find("fused_silica").expect("built-in record");
    let n = refractive_index(glass, 1.55_f64)?;
    println!("fused silica at 1.55 um: n = {n:.6}");
    Ok(())
}
```

```python
import pyrmathmaterialsoptical as optical

glass = optical.find("fused_silica")
assert glass is not None
n = optical.refractive_index(glass, 1.55)
print(f"fused silica at 1.55 um: n = {n:.6f}")
```

```text
fused silica at 1.55 um: n = 1.444024
```

This value gives the phase speed ratio for light in the glass at that wavelength.

## Convert an extinction value to absorption

Use extinction coefficient k = 0.00001 at wavelength 0.55 um. The result is in inverse micrometres.

```rust
use ricemath_materials_optical::{Error, absorption_coefficient};
fn main() -> Result<(), Error> {
    let alpha = absorption_coefficient(0.00001_f64, 0.55)?;
    println!("absorption at 0.55 um: alpha = {alpha:.6} 1/um");
    Ok(())
}
```

```python
import pyrmathmaterialsoptical as optical

alpha = optical.absorption_coefficient(0.00001, 0.55)
print(f"absorption at 0.55 um: alpha = {alpha:.6f} 1/um")
```

```text
absorption at 0.55 um: alpha = 0.000228 1/um
```

This coefficient describes how quickly light intensity falls with distance in the material.

## Estimate pulse travel from dispersion

At wavelength 1.55 um, use refractive index 1.5 and slope -0.02 per um. Calculate group index.

```rust
use ricemath_materials_optical::{Error, group_index};
fn main() -> Result<(), Error> {
    let ng = group_index(1.55_f64, 1.5, -0.02)?;
    println!("group index at 1.55 um: ng = {ng:.6}");
    Ok(())
}
```

```python
import pyrmathmaterialsoptical as optical

ng = optical.group_index(1.55, 1.5, -0.02)
print(f"group index at 1.55 um: ng = {ng:.6f}")
```

```text
group index at 1.55 um: ng = 1.531000
```

This index estimates the speed of a narrow pulse through the material.
