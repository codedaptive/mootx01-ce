// swift-tools-version: 6.2
//
// ContextDistillLib — deterministic distillation candidates for Model-Plus experiments.
//
// Ports distill_plus_converter.py and record_shape_classifier.py to Swift and Rust
// so the same logic runs both on-device (Swift, Apple platforms) and on
// PC/Linux (Rust). Complete-form reducers and passage views are deterministic;
// Foundation regex and local scanners implement the narrow supported grammars.
//
// Swift depends on MootProductIdentity (settings), CryptoKit (SHA-256) and Foundation;
// the Rust crate depends on moot-product-identity and substrate-kernel (sha256).

import PackageDescription

let package = Package(
    name: "ContextDistillLib",
    platforms: [
        .macOS("27.0"),
        .iOS("27.0"),
    ],
    products: [
        .library(
            name: "ContextDistillLib",
            targets: ["ContextDistillLib"]
        ),
    ],
    dependencies: [
        .package(name: "MootProductIdentity", path: "../MootProductIdentity"),
    ],
    targets: [
        .target(
            name: "ContextDistillLib",
            dependencies: [
                .product(name: "MootProductIdentity", package: "MootProductIdentity"),
            ]
        ),
        .testTarget(
            name: "ContextDistillLibTests",
            dependencies: ["ContextDistillLib"],
            // Vectors/ is copied into the test bundle so OracleVectors.swift can
            // load them via Bundle.module regardless of build system or test runner.
            // Oracle/ holds the frozen Python reference implementation and the
            // vector generators; they are documentation and tooling, not test
            // sources or resources, so SwiftPM must be told to leave them alone.
            exclude: ["Oracle"],
            resources: [
                .copy("Vectors"),
            ]
        ),
        .testTarget(
            name: "ContextDistillLibValidationTests",
            dependencies: ["ContextDistillLib"],
            path: "Tests/Validation/ContextDistillLibValidationTests",
            // Vectors is a symlink to ../../ContextDistillLibTests/Vectors, so this
            // bundle loads the one vector set the unit target, the Rust crate and
            // AriaMcpKit also read.
            resources: [ .copy("Vectors") ]
        ),
    ]
)
