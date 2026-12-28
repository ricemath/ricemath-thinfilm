// swift-tools-version: 6.0
import PackageDescription

let package = Package(
    name: "RiceMathThinfilm",
    products: [
        .library(name: "RiceMathThinfilm", targets: ["RiceMathThinfilm"]),
        .executable(name: "RiceMathThinfilmExample", targets: ["RiceMathThinfilmExample"]),
    ],
    targets: [
        .systemLibrary(name: "CRiceMathThinfilm", path: "Sources/CRiceMathThinfilm"),
        .target(name: "RiceMathThinfilm", dependencies: ["CRiceMathThinfilm"]),
        .executableTarget(name: "RiceMathThinfilmExample", dependencies: ["RiceMathThinfilm"]),
        .testTarget(
            name: "RiceMathThinfilmTests",
            dependencies: ["RiceMathThinfilm"],
            path: "tests/RiceMathThinfilmTests"),
    ],
    swiftLanguageModes: [.v6]
)
