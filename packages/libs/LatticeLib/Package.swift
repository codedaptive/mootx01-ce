// swift-tools-version: 6.2
//
// Package.swift — LatticeLib
//
// LatticeLib is the lattice/classification library: the FDC
// (Frame-Directed Classification) engine and the shared text
// primitives. The LatticeLib product depends on the in-repo libraries
// MootProductIdentity, SubstrateML and SubstrateKernel, and on no kit.

import PackageDescription

let package = Package(
    name: "LatticeLib",
    platforms: [
        .macOS("27.0"),
        .iOS("27.0"),
    ],
    products: [
        .library(
            name: "LatticeLib",
            targets: ["LatticeLib"]
        ),
    ],
    dependencies: [
        .package(name: "MootProductIdentity", path: "../MootProductIdentity"),
        // SubstrateML provides EigenvalueCentrality, which LexRank uses.
        // Substrate math is the right home for it.
        .package(path: "../SubstrateML"),
        // The semantic artifact loader verifies its pinned SHA-256 through the
        // shared substrate primitive before accepting model bytes.
        .package(path: "../SubstrateKernel"),
    ],
    targets: [
        .target(
            name: "LatticeLib",
            dependencies: [
                .product(name: "MootProductIdentity", package: "MootProductIdentity"),
                .product(name: "SubstrateML", package: "SubstrateML"),
                .product(name: "SubstrateKernel", package: "SubstrateKernel"),
            ],
            resources: [
                .process("Resources"),
            ]
        ),
        .testTarget(
            name: "LatticeLibTests",
            dependencies: ["LatticeLib"]
        ),
    ]
)
