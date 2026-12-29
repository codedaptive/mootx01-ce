// swift-tools-version: 6.2
//
// Package.swift — LatticeLibProviders
//
// LatticeLibProviders is the lattice classifier's GLiClass inference on
// Core AI and its host registration. It depends on LatticeLib,
// ModelRuntimeKit, ModelRuntimeKitProviders (the Core AI compute ladder) and
// Core AI, and on no other kit. It is its own package so the LatticeLib
// product carries no kit dependency.

import PackageDescription

let package = Package(
    name: "LatticeLibProviders",
    platforms: [
        .macOS("27.0"),
        .iOS("27.0"),
    ],
    products: [
        .library(name: "LatticeLibProviders", targets: ["LatticeLibProviders"]),
    ],
    dependencies: [
        .package(name: "LatticeLib", path: "../.."),
        .package(path: "../../../../kits/ModelRuntimeKit"),
    ],
    targets: [
        .target(
            name: "LatticeLibProviders",
            dependencies: [
                .product(name: "LatticeLib", package: "LatticeLib"),
                .product(name: "ModelRuntimeKit", package: "ModelRuntimeKit"),
                .product(name: "ModelRuntimeKitProviders", package: "ModelRuntimeKit"),
            ]
        ),
        .testTarget(
            name: "LatticeLibProvidersTests",
            dependencies: [
                "LatticeLibProviders",
                .product(name: "ModelRuntimeKit", package: "ModelRuntimeKit"),
                .product(name: "ModelRuntimeKitProviders", package: "ModelRuntimeKit"),
            ]
        ),
        .testTarget(
            name: "LatticeLibProvidersIntegrationTests",
            dependencies: [
                "LatticeLibProviders",
                .product(name: "ModelRuntimeKit", package: "ModelRuntimeKit"),
                .product(name: "ModelRuntimeKitProviders", package: "ModelRuntimeKit"),
                .product(name: "ModelRuntimeKitTestSupport", package: "ModelRuntimeKit"),
            ],
            path: "Tests/Integration/LatticeLibProvidersIntegrationTests"
        ),
    ]
)
