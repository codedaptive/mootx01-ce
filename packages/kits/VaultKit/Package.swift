// swift-tools-version:6.2
//
// VaultKit — bidirectional bridge between a MOOT estate and a
// human-readable Markdown vault (Obsidian as the first adapter).
//
// VaultKit inverts Karpathy's "LLM maintains a Markdown wiki" pattern:
// the substrate stays authoritative, and the vault is a projection
// (export) or an external source (import). The substrate is never the
// wiki.
//
// Layering: VaultKit sits ABOVE GeniusLocusKit (the verb/composition
// layer). It consumes GLK's handle-scoped capture, batch capture, recall,
// tunnel recall, node-name resolution, diary, reindex, encode-speed, and
// tombstone reads/verbs, plus LocusKit value types through their public
// products only — it modifies no substrate primitive, schema, bitmap, or enum.
//
// `NoteIR` and the pure mapping functions use Codable, flat field names,
// and no platform-only APIs.
//
// Platforms: macOS 27 / iOS 27, matching GeniusLocusKit.
//
// Logging: Apple OSLog, subsystem "com.mootx01.kit", category
// "VaultKit". Per CLAUDE.md.

import PackageDescription

let package = Package(
    name: "VaultKit",
    platforms: [
        .macOS("27.0"),
        .iOS("27.0"),
    ],
    products: [
        .library(
            name: "VaultKit",
            targets: ["VaultKit"]
        ),
    ],
    dependencies: [
        .package(name: "MootProductIdentity", path: "../../libs/MootProductIdentity"),
        .package(name: "GeniusLocusKit", path: "../GeniusLocusKit"),
        .package(name: "LocusKit", path: "../LocusKit"),
        .package(name: "SubstrateTypes", path: "../../libs/SubstrateTypes"),
        .package(name: "PersistenceKit", path: "../PersistenceKit"),
        // QueueKit: the outbound MemPalace pump (PalacePump.swift) uses the queue as
        // its checkpoint and pacing layer. Each note is a job, so a crash mid-pump
        // resumes from the queue, not from zero. Layering: VaultKit (above GLK) to
        // QueueKit (kit layer); no inversion.
        .package(name: "QueueKit", path: "../QueueKit"),
        // CorpusKit: test-only, for VaultKitIntegrationTests. The encode-enqueue tests
        // call kit.provision() with EmbeddingModel.deterministic to mount a Corpus, so
        // reindexMissing can return > 0 after a bulk import; the fact-pass tests build a
        // CorpusContentEngine for its vector store. No production code in VaultKit
        // imports CorpusKit.
        .package(name: "CorpusKit", path: "../CorpusKit"),
        // EstateEncryption: test-only, for VaultKitIntegrationTests. PalaceInitRefusalTests
        // installs the internal SQLite initialisation seam
        // (`EstateEncryptionMigrator.sqliteInitializeOverride`) through `@testable import`.
        // No production code in VaultKit imports EstateEncryption.
        .package(name: "EstateEncryption", path: "../../libs/EstateEncryption"),
    ],
    targets: [
        .target(
            name: "VaultKit",
            dependencies: [
                .product(name: "MootProductIdentity", package: "MootProductIdentity"),
                .product(name: "GeniusLocusKit", package: "GeniusLocusKit"),
                .product(name: "LocusKit", package: "LocusKit"),
                .product(name: "SubstrateTypes", package: "SubstrateTypes"),
                // R-261: route SQLCipher opens through PersistenceKit's initialisation gate.
                .product(name: "PersistenceKitSQLite", package: "PersistenceKit"),
                .product(name: "QueueKit", package: "QueueKit"),
            ],
            path: "Sources/VaultKit"
        ),
        // Test-support target, shared by the unit and integration test targets: the in-memory vault
        // (`MemoryResidentVaultFiles`), the ExchangeAdapter in-memory estate
        // (`ExchangeAdapterTestSupport`) and the VaultBridge estate and vault fixtures
        // (`VaultBridgeEstateFixtures`).
        // Not a product and not linked into the library target. `MemoryResidentVaultFiles` uses
        // `@testable import VaultKit` to conform to the internal `ResidentVaultFiles`.
        .target(
            name: "VaultKitTestSupport",
            dependencies: [
                "VaultKit",
                .product(name: "MootProductIdentity", package: "MootProductIdentity"),
                .product(name: "GeniusLocusKit", package: "GeniusLocusKit"),
                .product(name: "LocusKit", package: "LocusKit"),
                .product(name: "PersistenceKit", package: "PersistenceKit"),
                .product(name: "PersistenceKitInMemory", package: "PersistenceKit"),
            ],
            path: "Tests/VaultKitTestSupport"
        ),
        .testTarget(
            name: "VaultKitTests",
            dependencies: [
                "VaultKit",
                "VaultKitTestSupport",
                .product(name: "GeniusLocusKit", package: "GeniusLocusKit"),
                .product(name: "LocusKit", package: "LocusKit"),
                .product(name: "PersistenceKit", package: "PersistenceKit"),
                .product(name: "PersistenceKitInMemory", package: "PersistenceKit"),
                .product(name: "QueueKit", package: "QueueKit"),
                .product(name: "SubstrateTypes", package: "SubstrateTypes"),
            ],
            path: "Tests/VaultKitTests",
            // Test fixtures are read through #filePath, not Bundle.module.
            exclude: ["Fixtures"]
        ),
        // Integration by path (S-456): provisioned-estate encode-enqueue tests, the on-disk
        // SQLite estate and queue.sqlite stamp test, the MemPalace fixture-file tests, the
        // PalaceBridge fixture-palace import tests, the refused-batch, init-refusal and
        // reimport-after-backfill palace tests, the opt-in live MemPalace pump test
        // (PalacePumpLiveTests), the fact-pass tests, the VaultBridge withholding tests
        // (VaultBridgeWithholdingTests), the VaultBridge estate-import tests
        // (VaultBridgeTests+EstateImport.swift), the vault-class mark import and backfill tests
        // (VaultClassMarkerTests), the export-manifest disk tests
        // (VaultExportManifestDiskTests), the resident-service tests that need the real disk
        // or clock, the resident clock and cancelled-start tests among them
        // (suite VaultResidentDiskTests; the clock and cancelled-start tests are in
        // VaultResidentDiskClockTests.swift), the resident restart-stamp tests (ResidentRestartStampTests),
        // the resident start-refusal tests (VaultResidentStartRefusalTests), the
        // projection-handoff test (VaultBridgeProjectionHandoffTests), the MCP child-spawn tests
        // (MCPChildSpawnTests, in MCPChildSpawnTests.swift and MCPStdioClientStderrTests.swift)
        // and the shared-vector suites that read Tests/VaultKitTests/Fixtures at run time
        // (ResidentVectorTests, MootIDDecodeVectorTests, VaultExportManifestGoldenFixtureTests).
        // ResidentTestEstate.swift holds the in-memory estate helper the withholding,
        // restart-stamp, start-refusal, resident clock and cancelled-start tests share, and
        // the firstOutcome helper both MCP child-spawn test files share; both test targets
        // share the in-memory vault from VaultKitTestSupport. Fixtures are read through
        // #filePath from Tests/VaultKitTests/Fixtures.
        .testTarget(
            name: "VaultKitIntegrationTests",
            dependencies: [
                "VaultKit",
                "VaultKitTestSupport",
                .product(name: "CorpusKit", package: "CorpusKit"),
                .product(name: "GeniusLocusKit", package: "GeniusLocusKit"),
                .product(name: "LocusKit", package: "LocusKit"),
                .product(name: "PersistenceKit", package: "PersistenceKit"),
                .product(name: "PersistenceKitInMemory", package: "PersistenceKit"),
                // The encode-stamp test opens an on-disk SQLite estate and its queue.sqlite;
                // the palace fixture builders open their fixture palaces through it (R-261).
                .product(name: "PersistenceKitSQLite", package: "PersistenceKit"),
                // PalaceInitRefusalTests reaches the SQLite init seam via `@testable import EstateEncryption`.
                .product(name: "EstateEncryption", package: "EstateEncryption"),
                // The encode-stamp test reads the encode stream's jobs through QueueKit.
                .product(name: "QueueKit", package: "QueueKit"),
                .product(name: "SubstrateTypes", package: "SubstrateTypes"),
            ],
            path: "Tests/Integration/VaultKitIntegrationTests"
        ),
    ]
)
