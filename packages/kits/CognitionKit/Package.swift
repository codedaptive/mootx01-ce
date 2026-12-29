// swift-tools-version: 6.2
//
// CognitionKit is the behaviour-recipe layer of the MOOTx01 substrate.
// Recipes sequence NeuronKit reasoning and GeniusLocusKit estate operations.
//
// The library target depends on the in-tree GeniusLocusKit, NeuronKit,
// LocusKit, SubstrateTypes, IntellectusLib, SubstrateML and ContextDistillLib.
// The unit test target CognitionKitTests also uses ModelRuntimeKit,
// PersistenceKit, QueueKit, CorpusKit and SynapseKit. The integration test
// target CognitionKitIntegrationTests is declared only when GROUP=integration.
// Both test targets share the helpers in CognitionKitTestSupport, a regular
// target that is not a product.
// Package dependencies are declared as local paths.

import PackageDescription
import Foundation

let group = ProcessInfo.processInfo.environment["GROUP"]

var targets: [Target] = [
        .target(
            name: "CognitionKit",
            dependencies: [
                .product(name: "GeniusLocusKit", package: "GeniusLocusKit"),
                .product(name: "NeuronKit", package: "NeuronKit"),
                .product(name: "LocusKit", package: "LocusKit"),
                .product(name: "SubstrateTypes", package: "SubstrateTypes"),
                // Telemetry leaf — see dependency note above.
                .product(name: "IntellectusLib", package: "IntellectusLib"),
                .product(name: "SubstrateML", package: "SubstrateML"),
                .product(name: "ContextDistillLib", package: "ContextDistillLib"),
            ],
            path: "Sources/CognitionKit"
        ),
        // Fixtures shared by test targets; not a product.
        .target(
            name: "CognitionKitTestSupport",
            dependencies: [
                "CognitionKit",
                .product(name: "GeniusLocusKit", package: "GeniusLocusKit"),
                .product(name: "LocusKit", package: "LocusKit"),
                .product(name: "SubstrateML", package: "SubstrateML"),
                .product(name: "SubstrateTypes", package: "SubstrateTypes"),
            ],
            path: "Tests/CognitionKitTestSupport"
        ),
        .testTarget(
            name: "CognitionKitTests",
            dependencies: [
                "CognitionKit",
                "CognitionKitTestSupport",
                .product(name: "ContextDistillLib", package: "ContextDistillLib"),
                .product(name: "ModelRuntimeKit", package: "ModelRuntimeKit"),
                .product(name: "ModelRuntimeKitProviders", package: "ModelRuntimeKit"),
                .product(name: "GeniusLocusKit", package: "GeniusLocusKit"),
                .product(name: "NeuronKit", package: "NeuronKit"),
                .product(name: "LocusKit", package: "LocusKit"),
                .product(name: "SubstrateTypes", package: "SubstrateTypes"),
                // SubstrateML provides ARM types (MiningThresholds) used
                // in AssociationRulesTests.
                .product(name: "SubstrateML", package: "SubstrateML"),
                .product(name: "PersistenceKit", package: "PersistenceKit"),
                .product(name: "PersistenceKitInMemory", package: "PersistenceKit"),
                // SQLite backend: used by CK-CN-4 to prove that the
                // .full hydration override in Contradiction is exercised
                // against the real blob-gated storage path. InMemory
                // masks the bug; SQLite enforces it.
                .product(name: "PersistenceKitSQLite", package: "PersistenceKit"),
                .product(name: "QueueKit", package: "QueueKit"),
                .product(name: "CorpusKit", package: "CorpusKit"),
                // Test-only: the recall tests' estate fixtures build a VectorStore.
                .product(name: "SynapseKit", package: "SynapseKit"),
            ],
            path: "Tests/CognitionKitTests",
            // Shared conformance vectors — one artifact read by the Swift
            // CognitionVectorConformanceTests suite AND by
            // rust/tests/cognition_conformance/migration_ranking.rs.
            resources: [.copy("Fixtures")],
        ),
]
// Tests/Integration/ selects the integration group (scripts/moot-test).
// The scoped-recall fact-match and no-corpus tests, the SQLite trace-budget
// test and the migration confirmation-instant tests open live estates; they
// do not belong in unit.
// moot-test exports GROUP for group runs and unsets it for unit, so a unit run never declares or compiles this target.
if group == "integration" {
    targets.append(.testTarget(
        name: "CognitionKitIntegrationTests",
        dependencies: [
            "CognitionKit",
            "CognitionKitTestSupport",
            .product(name: "CorpusKit", package: "CorpusKit"),
            .product(name: "SynapseKit", package: "SynapseKit"),
            .product(name: "PersistenceKit", package: "PersistenceKit"),
            .product(name: "PersistenceKitInMemory", package: "PersistenceKit"),
            .product(name: "PersistenceKitSQLite", package: "PersistenceKit"),
            .product(name: "QueueKit", package: "QueueKit"),
            .product(name: "SubstrateML", package: "SubstrateML"),
            .product(name: "SubstrateTypes", package: "SubstrateTypes"),
            .product(name: "LocusKit", package: "LocusKit"),
            .product(name: "NeuronKit", package: "NeuronKit"),
            .product(name: "GeniusLocusKit", package: "GeniusLocusKit"),
        ],
        path: "Tests/Integration/CognitionKitIntegrationTests"
    ))
}

let package = Package(
    name: "CognitionKit",
    platforms: [
        // Minimum deployment versions for this package: macOS 27 and iOS 27.
        .macOS("27.0"),
        .iOS("27.0"),
    ],
    products: [
        .library(
            name: "CognitionKit",
            targets: ["CognitionKit"]
        ),
    ],
    traits: [],
    dependencies: [
        .package(path: "../GeniusLocusKit"),
        .package(path: "../NeuronKit"),
        .package(path: "../LocusKit"),
        .package(path: "../../libs/SubstrateTypes"),
        // IntellectusLib provides recipe-run telemetry.
        .package(path: "../../libs/IntellectusLib"),
        // SubstrateML provides the ARM engine (mineAssociationRules,
        // MiningThresholds, AssociationRule, Item) consumed by AssociationRules.swift.
        .package(path: "../../libs/SubstrateML"),
        .package(path: "../../libs/ContextDistillLib"),
        // ModelRuntimeKit and its providers are used by the test target.
        .package(path: "../ModelRuntimeKit"),
        // PersistenceKit's in-memory and SQLite backends are test-only
        // dependencies. Most recipe tests run on CognitionKit's internal read
        // seam with in-memory fakes and open no estate; the end-to-end tests
        // that keep a live GeniusLocusKit estate open it on these backends.
        // SQLite backs the Contradiction (CK-CN-4) and TrustLens (CK-TR-4)
        // tests that prove content hydration is not silently masked by
        // InMemory, which returns content regardless of hydrationLevel.
        // Declared at the package level; wired only into the test targets.
        .package(path: "../PersistenceKit"),
        // Test-only queue observation and encode-job payload decoding.
        .package(path: "../QueueKit"),
        .package(path: "../CorpusKit"),
        // Test-only: the recall tests' estate fixtures build a VectorStore.
        .package(path: "../SynapseKit"),
    ],
    targets: targets
)
