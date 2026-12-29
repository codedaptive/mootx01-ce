// swift-tools-version:6.2
//
// Package.swift — ConvergenceKit
//
// ConvergenceKit replicates PersistenceKit operations across device or
// perimeter boundaries. Backends: CloudKit (Apple ecosystem), Federation
// (signed Ed25519 envelope exchange), None (single-device passthrough).

import PackageDescription
import Foundation

let group = ProcessInfo.processInfo.environment["GROUP"]

var targets: [Target] = [
        // Core protocols + types.
        .target(
            name: "ConvergenceKit",
            dependencies: [
                "SubstrateTypes",
                .product(name: "PersistenceKit", package: "PersistenceKit"),
            ],
            path: "Sources/ConvergenceKit"
        ),
        .target(
            name: "ConvergenceKitAppleSecurity",
            dependencies: [
                .product(name: "MootProductIdentity", package: "MootProductIdentity"),
                "ConvergenceKit",
            ],
            path: "Sources/ConvergenceKitAppleSecurity"
        ),

        // Backends.
        .target(
            name: "ConvergenceKitNone",
            dependencies: [
                "ConvergenceKit",
                "SubstrateTypes",
                .product(name: "PersistenceKit", package: "PersistenceKit"),
            ],
            path: "Sources/ConvergenceKitNone"
        ),
        .target(
            name: "ConvergenceKitCloudKit",
            dependencies: [
                .product(name: "MootProductIdentity", package: "MootProductIdentity"),
                "ConvergenceKit",
                "SubstrateTypes",
                .product(name: "PersistenceKit", package: "PersistenceKit"),
            ],
            path: "Sources/ConvergenceKitCloudKit"
        ),
        .target(
            name: "ConvergenceKitFederation",
            dependencies: [
                .product(name: "MootProductIdentity", package: "MootProductIdentity"),
                "ConvergenceKit",
                "SubstrateTypes",
                .product(name: "PersistenceKit", package: "PersistenceKit"),
                .product(name: "Crypto", package: "swift-crypto"),
            ],
            path: "Sources/ConvergenceKitFederation"
        ),
        .target(
            name: "ConvergenceKitSchemaMigrations",
            dependencies: [
                "ConvergenceKit",
                "ConvergenceKitFederation",
                .product(name: "PersistenceKit", package: "PersistenceKit"),
                .product(name: "PersistenceKitSchemaMigrations", package: "PersistenceKit"),
            ],
            path: "Sources/ConvergenceKitSchemaMigrations"
        ),

        // Conformance fixture library (reused by every backend's test target).
        .target(
            name: "ConvergenceKitConformance",
            dependencies: [
                "ConvergenceKit",
                "SubstrateTypes",
                .product(name: "PersistenceKit", package: "PersistenceKit"),
                .product(name: "PersistenceKitInMemory", package: "PersistenceKit"),
            ],
            path: "Tests/ConvergenceKitConformance"
        ),

        // Two-estate fixture exported for product integration tests only.
        .target(
            name: "ConvergenceKitCloudKitTestSupport",
            dependencies: ["ConvergenceKit", "ConvergenceKitCloudKit", "SubstrateTypes",
                .product(name: "PersistenceKitInMemory", package: "PersistenceKit")],
            path: "Tests/ConvergenceKitCloudKitTests/Harness",
            exclude: ["ConvergenceScenarios.swift", "SlotFencingScenarios.swift"],
            sources: ["TwoEstateFixture.swift", "ConvergenceReport.swift", "FixtureError.swift", "CloudZoneFake.swift",
                      "FaultInjector.swift", "FaultScript.swift", "FaultTarget.swift",
                      "CloudKitStateActor+TwoEstateFixture.swift", "TwoEstateFixture+WriteLocal.swift",
                      "TwoEstateFixture+Convergence.swift", "TwoEstateFixture+Inspection.swift",
                      "CloudZoneFake+ModifyRecords.swift", "CloudZoneFake+CloudKitDatabaseProtocol.swift"]
        ),

        // Marker-based observer ordering for Federation integration tests only.
        .target(
            name: "ConvergenceKitFederationTestSupport",
            dependencies: ["ConvergenceKit", "ConvergenceKitFederation",
                .product(name: "PersistenceKit", package: "PersistenceKit")],
            path: "Tests/ConvergenceKitFederationTestSupport"
        ),

        // Test targets.
        .testTarget(
            name: "ConvergenceKitConformanceTests",
            dependencies: ["ConvergenceKit", "SubstrateTypes"],
            path: "Tests/ConvergenceKitConformanceTests"
        ),
        .testTarget(
            name: "ConvergenceKitTests",
            dependencies: [
                "ConvergenceKit",
                "SubstrateTypes",
                // PendingSkewQueueTests, PendingSkewQueueClockTests, SkewReplayTests
                // and SkewInexactTimestampTests use InMemoryStorage to exercise
                // PendingSkewQueue and SkewReplay in isolation.
                .product(name: "PersistenceKitInMemory", package: "PersistenceKit"),
            ],
            path: "Tests/ConvergenceKitTests"
        ),
        .testTarget(
            name: "ConvergenceKitAppleSecurityTests",
            dependencies: [
                "ConvergenceKitAppleSecurity",
                "ConvergenceKit",
            ],
            path: "Tests/ConvergenceKitAppleSecurityTests"
        ),
        .testTarget(
            name: "ConvergenceKitNoneTests",
            dependencies: [
                "ConvergenceKit",
                "ConvergenceKitNone",
                "ConvergenceKitConformance",
                .product(name: "PersistenceKitInMemory", package: "PersistenceKit"),
            ],
            path: "Tests/ConvergenceKitNoneTests"
        ),
        .testTarget(
            name: "ConvergenceKitCloudKitTests",
            dependencies: [
                "ConvergenceKitCloudKitTestSupport",
                "ConvergenceKit",
                "ConvergenceKitCloudKit",
                "ConvergenceKitConformance",
                .product(name: "PersistenceKitInMemory", package: "PersistenceKit"),
                .product(name: "PersistenceKitSQLite", package: "PersistenceKit"),
            ],
            path: "Tests/ConvergenceKitCloudKitTests",
            exclude: ["Harness/TwoEstateFixture.swift", "Harness/ConvergenceReport.swift", "Harness/FixtureError.swift",
                      "Harness/CloudZoneFake.swift", "Harness/FaultInjector.swift", "Harness/FaultScript.swift",
                      "Harness/FaultTarget.swift", "Harness/CloudKitStateActor+TwoEstateFixture.swift",
                      "Harness/TwoEstateFixture+WriteLocal.swift", "Harness/TwoEstateFixture+Convergence.swift",
                      "Harness/TwoEstateFixture+Inspection.swift", "Harness/CloudZoneFake+ModifyRecords.swift",
                      "Harness/CloudZoneFake+CloudKitDatabaseProtocol.swift"]
        ),
        .testTarget(
            name: "ConvergenceKitFederationTests",
            dependencies: [
                "ConvergenceKitFederationTestSupport",
                "ConvergenceKit",
                "ConvergenceKitFederation",
                // Needed to call CKSideSchema.ensure in retention tests that
                // verify OutboxStore.deleteMatchingParked works when the CK outbox table
                // exists on a storage instance also used by the Federation backend.
                "ConvergenceKitCloudKit",
                "ConvergenceKitConformance",
                .product(name: "PersistenceKitInMemory", package: "PersistenceKit"),
                .product(name: "PersistenceKitSQLite", package: "PersistenceKit"),
            ],
            path: "Tests/ConvergenceKitFederationTests"
        ),
        .testTarget(
            name: "ConvergenceKitSchemaMigrationsTests",
            dependencies: [
                "ConvergenceKitSchemaMigrations",
                "ConvergenceKit",
                "ConvergenceKitFederation",
                .product(name: "PersistenceKit", package: "PersistenceKit"),
                .product(name: "PersistenceKitSchemaMigrations", package: "PersistenceKit"),
                .product(name: "PersistenceKitInMemory", package: "PersistenceKit"),
                .product(name: "PersistenceKitSQLite", package: "PersistenceKit"),
            ],
            path: "Tests/ConvergenceKitSchemaMigrationsTests"
        ),
]
// moot-test exports GROUP for group runs and unsets it for unit, so a unit run never declares or compiles these targets.
if group == "integration" {
    targets.append(.testTarget(
        name: "ConvergenceKitIntegrationTests",
        dependencies: [
            "ConvergenceKitCloudKitTestSupport",
            "ConvergenceKitFederationTestSupport",
            "ConvergenceKit",
            "ConvergenceKitCloudKit",
            "ConvergenceKitFederation",
            "SubstrateTypes",
            .product(name: "PersistenceKit", package: "PersistenceKit"),
            .product(name: "PersistenceKitInMemory", package: "PersistenceKit"),
            .product(name: "PersistenceKitSQLite", package: "PersistenceKit"),
        ],
        path: "Tests/Integration/ConvergenceKitIntegrationTests"
    ))
    targets.append(.testTarget(
        name: "ConvergenceKitSecretSyncConformanceTests",
        dependencies: [
            "ConvergenceKit",
            "ConvergenceKitAppleSecurity",
            "ConvergenceKitCloudKit",
        ],
        path: "Tests/Integration/ConvergenceKitSecretSyncConformanceTests"
    ))
}
// The signed host's main.swift as a module, so its custody tests can @testable import it; a test never runs its
// top-level code. The Xcode app target U3SignedHost consumes this package but links only the ConvergenceKit and
// ConvergenceKitAppleSecurity products, so it never builds this target; the distinct name U3SignedHostApp keeps the
// two modules apart even when GROUP=integration declares it.
if group == "integration" {
    targets.append(.executableTarget(
        name: "U3SignedHostApp",
        dependencies: [
            "ConvergenceKit",
            "ConvergenceKitAppleSecurity",
        ],
        path: "U3SignedHost/App",
        exclude: ["Info.plist", "U3SignedHost.entitlements"],
        sources: ["main.swift"]
    ))
    targets.append(.testTarget(
        name: "U3SignedHostCustodyTests",
        dependencies: [
            "U3SignedHostApp",
            "ConvergenceKit",
            "ConvergenceKitAppleSecurity",
        ],
        path: "Tests/Integration/U3SignedHostCustodyTests"
    ))
}

let package = Package(
    name: "ConvergenceKit",
    platforms: [
        .macOS("27.0"),
        .iOS("27.0"),
    ],
    products: [
        .library(name: "ConvergenceKit", targets: ["ConvergenceKit"]),
        .library(
            name: "ConvergenceKitAppleSecurity",
            targets: ["ConvergenceKitAppleSecurity"]
        ),
        .library(name: "ConvergenceKitNone", targets: ["ConvergenceKitNone"]),
        .library(name: "ConvergenceKitCloudKit", targets: ["ConvergenceKitCloudKit"]),
        .library(name: "ConvergenceKitFederation", targets: ["ConvergenceKitFederation"]),
        .library(name: "ConvergenceKitSchemaMigrations", targets: ["ConvergenceKitSchemaMigrations"]),
        .library(name: "ConvergenceKitCloudKitTestSupport", targets: ["ConvergenceKitCloudKitTestSupport"]),
        .library(name: "ConvergenceKitFederationTestSupport", targets: ["ConvergenceKitFederationTestSupport"]),
    ],
    dependencies: [
        .package(name: "MootProductIdentity", path: "../../libs/MootProductIdentity"),
        .package(path: "../../libs/SubstrateTypes"),
        .package(path: "../PersistenceKit"),
        .package(url: "https://github.com/apple/swift-crypto.git", from: "4.0.0"),
    ],
    targets: targets
)
