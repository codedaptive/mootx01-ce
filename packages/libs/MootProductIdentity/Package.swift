// swift-tools-version:6.2
//
// Package.swift — MootProductIdentity
//
// The one place the product says who it is on disk and in logs. Every kit
// and app that needs the Application Support folder name, the logging
// subsystem, or a bundle identifier reads it from here instead of spelling
// its own copy. Foundation library: no dependencies, so every package can
// import it without inverting layering.
//
// Pinned to Fixtures/product_identity.json by a conformance test. The Rust
// twin, rust/ (crate moot-product-identity), is pinned to the same fixture by
// its own parity test; a value changes in all three places together.
import PackageDescription

let package = Package(
    name: "MootProductIdentity",
    platforms: [
        .macOS("27.0"),
        .iOS("27.0"),
    ],
    products: [
        .library(name: "MootProductIdentity", targets: ["MootProductIdentity"]),
    ],
    targets: [
        .target(
            name: "MootProductIdentity",
            path: "Sources/MootProductIdentity"
        ),
        // The fixture-parity scanner, shared by the unit and integration test targets: a
        // test target cannot depend on another test target, and two targets cannot share a
        // source file.
        .target(
            name: "MootProductIdentityTestSupport",
            path: "Tests/Support/MootProductIdentityTestSupport"
        ),
        .testTarget(
            name: "MootProductIdentityTests",
            dependencies: ["MootProductIdentity", "MootProductIdentityTestSupport"],
            path: "Tests/MootProductIdentityTests",
            resources: [.copy("../../Fixtures/product_identity.json")]
        ),
        .testTarget(
            name: "MootProductIdentityIntegrationTests",
            dependencies: ["MootProductIdentity", "MootProductIdentityTestSupport"],
            path: "Tests/Integration/MootProductIdentityIntegrationTests"
        ),
    ]
)
