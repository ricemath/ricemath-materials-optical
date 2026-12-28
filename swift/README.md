# Swift optical materials

**Languages:** [Rust](https://github.com/ricemath/ricemath-materials-optical/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-materials-optical/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-materials-optical/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-materials-optical/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-materials-optical/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-materials-optical/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-materials-optical/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-materials-optical/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-materials-optical/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-materials-optical/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-materials-optical/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-materials-optical/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-materials-optical/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-materials-optical/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-materials-optical/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-materials-optical/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-materials-optical/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-materials-optical/blob/main/vb/README.md)

This package calculates the refractive index and the permittivity of glass, crystal, gas and metal.
It calls the C library. Use it with Swift 6 on Linux. The parts for iPhone and Mac are not in this release.

## Install

Build the C library with cargo. Then add a path dependency on the `swift/` folder.

```sh
cargo build --release --offline --locked -p ricemath-materials-optical-capi
```

In the `Package.swift` file of your program, depend on that folder:

```swift
dependencies: [
    .package(path: "swift"),
],
targets: [
    .executableTarget(
        name: "YourProgram",
        dependencies: [
            .product(name: "RiceMathMaterialsOptical", package: "swift"),
        ]
    ),
]
```

Link the program with `-L` and `-rpath`. Point both at the folder that holds
`libricemath_materials_optical_capi.so`.

## Example

```swift
import Foundation
import RiceMathMaterialsOptical

@main
enum ExampleMain {
    static func main() {
        do {
            guard let silica = try RiceMathMaterialsOptical.find("fused_silica") else {
                print("fused_silica is absent")
                return
            }
            let index = try RiceMathMaterialsOptical.refractiveIndex(silica, 0.5876)
            let line = String(
                format: "n(0.5876 um) = %.6f",
                locale: Locale(identifier: "en_US_POSIX"),
                index)
            print(line)
        } catch {
            print("example failed")
            return
        }
        do {
            _ = try RiceMathMaterialsOptical.photonEnergyEv(-1.0)
            print("expected an error")
        } catch let error as OpticalError {
            let name = RiceMathMaterialsOptical.errorKindName(error.code)
            print("\(name): \(error.field): \(error.reason)")
        } catch {
            print("unexpected error")
        }
        do {
            let sample = Measured<Double>(value: 0.8, stdDev: 0.0001)
            let result = try RiceMathMaterialsOptical.photonEnergyEv(sample)
            let out = result.outputs[0]
            let head = String(
                format: "E(0.8 um) = %.6f eV, stdDev = %.6e, note = %d ",
                locale: Locale(identifier: "en_US_POSIX"),
                out.value, out.stdDev, out.note)
            print(head + out.noteText)
        } catch {
            print("measured call failed")
        }
    }
}
```

Output:

```text
PENDING
```

## Errors

A failed call throws `OpticalError`. Read `kind`, `field` and `reason`.
`kind` is one of `invalidInput`, `noValue`, `nullPointer`, `panic` and `unknownError`.
`code` is the C status code. `field` names the bad input. `reason` explains the failure.
`set` holds presence bits: 1 for expected, 2 for found, 4 for index, 8 for the expected value and 16 for the found value.
Unused numeric fields are zero. The example catches an error and continues.

## A result with a standard deviation

Pass `Measured` values to the same function. The result is a `PropagationResult`.
Each output has `value`, `stdDev`, `gradient`, `note`, `noteText` and `available`.
Read `note` before you use `stdDev`.
A note of 0 means there is no warning. `noteText` is then `no warning`.
Note kind 1 means `near_limit`: the interval of two standard deviations crosses a limit.
Note kind 2 means the standard deviation is not usable, and `available` is false.
The kind is the low byte of `note`. The input position is `note / 256 - 1`.
`noteText` is the text of that note.

## Functions

`Float` inputs and measured inputs share the line of the `Double` function.
The call name in parentheses is the Swift name.

<!-- swift-functions: start -->
<!-- swift-functions: end -->

## Release notes

This release calls the C library from Swift 6 on Linux. The parts for iPhone and Mac are not in this release.


---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-materials-optical/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-materials-optical/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
