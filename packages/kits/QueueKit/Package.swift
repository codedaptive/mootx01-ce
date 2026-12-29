// swift-tools-version:6.2
//
// Package.swift — QueueKit
//
// General-purpose queuing library.
// Two conforming backends: FilesystemBackend (POSIX maildir) and
// PersistenceKitBackend. Dependencies: SubstrateTypes (HLC), PersistenceKit
// and IntellectusLib supplies self-report telemetry.
// ConvergenceKit is application-layer composition and is intentionally NOT a
// dependency.

import Foundation
import PackageDescription

let package = Package(
    name: "QueueKit",
    platforms: [.macOS("27.0"), .iOS("27.0")],
    products: [
        .library(name: "QueueKit", targets: ["QueueKit"]),
    ],
    dependencies: [
        .package(path: "../../libs/SubstrateTypes"),
        .package(path: "../PersistenceKit"),
        // IntellectusLib: self-report telemetry via QueueKitTelemetry.swift.
        // Lib-layer dependency; layering does not invert.
        .package(path: "../../libs/IntellectusLib"),
        // ConvergenceKit is NOT listed here — SPEC I-10.
    ],
    targets: [
        .target(
            name: "QueueKit",
            dependencies: [
                .product(name: "SubstrateTypes", package: "SubstrateTypes"),
                .product(name: "PersistenceKit", package: "PersistenceKit"),
                .product(name: "IntellectusLib", package: "IntellectusLib"),
            ],
            // Privacy manifest: cleanStaleTmpFiles reads file
            // modification dates (FileTimestamp C617.1); the manifest rides
            // the resource bundle so Xcode's privacy report aggregates it.
            resources: [.copy("PrivacyInfo.xcprivacy")]
        ),
        .target(
            name: "QueueKitSharedTestSupport",
            dependencies: [
                "QueueKit",
                .product(name: "SubstrateTypes", package: "SubstrateTypes"),
                .product(name: "PersistenceKit", package: "PersistenceKit"),
                .product(name: "PersistenceKitInMemory", package: "PersistenceKit"),
            ],
            path: "Tests/QueueKitSharedTestSupport"
        ),
        .testTarget(
            name: "QueueKitTests",
            dependencies: [
                "QueueKit",
                "QueueKitSharedTestSupport",
                .product(name: "SubstrateTypes", package: "SubstrateTypes"),
                .product(name: "PersistenceKit", package: "PersistenceKit"),
                .product(name: "PersistenceKitInMemory", package: "PersistenceKit"),
                // Test-only: the live PostgreSQL cases
                // (PersistenceKitBackendPostgreSQLTests, gated on
                // POSTGRES_TEST_URL) run the backend over a real server.
                .product(name: "PersistenceKitPostgreSQL", package: "PersistenceKit"),
            ],
            resources: [.copy("Fixtures")]
        ),
    ]
)

if ProcessInfo.processInfo.environment["GROUP"] == "integration" {
    package.targets.append(.testTarget(
        name: "QueueKitIntegrationTests",
        dependencies: [
            "QueueKit",
            "QueueKitSharedTestSupport",
            .product(name: "SubstrateTypes", package: "SubstrateTypes"),
            .product(name: "PersistenceKit", package: "PersistenceKit"),
            .product(name: "PersistenceKitInMemory", package: "PersistenceKit"),
        ],
        path: "Tests/Integration/QueueKitIntegrationTests"
    ))
}
