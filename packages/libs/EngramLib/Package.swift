// swift-tools-version:6.2
//
// EngramLib — product-facing Swift library for 256-bit engram
// similarity and retrieval. Wraps SubstrateKernel behind a stable,
// minimal API. Consumers do not see kernel selection, dispatcher
// logic, or substrate internals.
//
// Depends on ../SubstrateTypes (Fingerprint256, Jaccard) and
// ../SubstrateKernel (PortableKernel).

import PackageDescription

let package = Package(
    name: "EngramLib",
    platforms: [
        .macOS("27.0"),
        .iOS("27.0"),
    ],
    products: [
        .library(
            name: "EngramLib",
            targets: ["EngramLib"]
        ),
    ],
    dependencies: [
        .package(path: "../SubstrateTypes"),
        .package(path: "../SubstrateKernel"),
    ],
    targets: [
        .target(
            name: "EngramLib",
            dependencies: ["SubstrateTypes", "SubstrateKernel"]
        ),
        .testTarget(
            name: "EngramLibTests",
            dependencies: ["EngramLib"]
        ),
    ]
)
