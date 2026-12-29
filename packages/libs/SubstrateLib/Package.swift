// swift-tools-version:6.2
//
// Package.swift — SubstrateLib
//
// SubstrateLib is the orchestration layer of the four-package substrate
// split. It
// owns the nine-verb mechanics and the row-state automaton — the control
// surface that composes the three sub-packages — plus the AuditGate write
// gate. The value types live in SubstrateTypes, the hardware-dispatched
// kernels in SubstrateKernel, and the cold-path / ML algorithms in
// SubstrateML; SubstrateLib depends on all three. Each sub-package is a
// direct dependency; callers that need sub-package symbols import them
// separately.
//
// Cross-backend bit-identity is gated in the sub-packages' own tests.

import PackageDescription

let package = Package(
    name: "SubstrateLib",
    platforms: [
        .macOS("27.0"),
        .iOS("27.0"),
    ],
    products: [
        .library(
            name: "SubstrateLib",
            targets: ["SubstrateLib"]
        ),
    ],
    dependencies: [
        // The orchestration layer composes all three sub-packages:
        // value types (SubstrateTypes), hardware kernels
        // (SubstrateKernel — AuditGate's bit_field/sha256), and the
        // cold-path / ML algorithms (SubstrateML).
        .package(path: "../SubstrateTypes"),
        .package(path: "../SubstrateKernel"),
        .package(path: "../SubstrateML"),
        // IntellectusLib is the zero-dependency telemetry floor: stat
        // model + StatsSink + Intellectus global holder + short-circuit
        // report gate. It sits BELOW SubstrateLib in the topology
        // (depends on nothing in the repo), so this dependency does not
        // invert layering.
        .package(path: "../IntellectusLib"),
    ],
    targets: [
        .target(
            name: "SubstrateLib",
            dependencies: [
                "SubstrateTypes",
                "SubstrateKernel",
                "SubstrateML",
                .product(name: "IntellectusLib", package: "IntellectusLib"),
            ],
            path: "Sources/SubstrateLib"
        ),
        .testTarget(
            name: "SubstrateLibTests",
            dependencies: [
                "SubstrateLib",
                "SubstrateTypes",
                "SubstrateKernel",
                "SubstrateML",
                .product(name: "IntellectusLib", package: "IntellectusLib"),
            ],
            path: "Tests/SubstrateLibTests"
        ),
    ]
)
