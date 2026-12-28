// swift-tools-version: 6.0
import PackageDescription

let package = Package(
    name: "RiceMathMaterialsOptical",
    products: [
        .library(name: "RiceMathMaterialsOptical", targets: ["RiceMathMaterialsOptical"]),
        .executable(name: "RiceMathMaterialsOpticalExample", targets: ["RiceMathMaterialsOpticalExample"]),
    ],
    targets: [
        .systemLibrary(name: "CRiceMathMaterialsOptical"),
        .target(
            name: "RiceMathMaterialsOptical",
            dependencies: ["CRiceMathMaterialsOptical"],
            swiftSettings: [.swiftLanguageMode(.v6)]
        ),
        .executableTarget(
            name: "RiceMathMaterialsOpticalExample",
            dependencies: ["RiceMathMaterialsOptical", "CRiceMathMaterialsOptical"],
            swiftSettings: [.swiftLanguageMode(.v6)]
        ),
        .testTarget(
            name: "RiceMathMaterialsOpticalTests",
            dependencies: ["RiceMathMaterialsOptical", "CRiceMathMaterialsOptical"],
            path: "tests/RiceMathMaterialsOpticalTests",
            swiftSettings: [.swiftLanguageMode(.v6)]
        ),
    ]
)
