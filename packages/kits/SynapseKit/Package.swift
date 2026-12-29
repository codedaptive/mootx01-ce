// swift-tools-version:6.2
//
// SynapseKit — on-device embedding generation and vector storage.
// Per spec I-4, every stored vector carries the model ID and version
// that produced it. The kit's foundational abstraction is the
// `EmbeddingProvider` protocol; concrete adapters (for example MiniLM)
// conform to it and storage code remains pluggable.
//
// SynapseKit consumes PersistenceKit's Storage and RowStore protocols for
// storage, so storage ownership stays outside this package. EngramLib supplies the
// Engram type and Hamming distances; SubstrateML supplies the FloatSimHash
// projection from float vectors to engrams.
//
// IntellectusLib has zero repo dependencies, so this edge cannot form a cycle.

import PackageDescription

let package = Package(
    name: "SynapseKit",
    platforms: [.macOS("27.0"), .iOS("27.0")],
    products: [
        .library(name: "SynapseKit", targets: ["SynapseKit"]),
        .library(name: "SynapseKitSchemaMigrations", targets: ["SynapseKitSchemaMigrations"]),
    ],
    dependencies: [
        .package(name: "MootProductIdentity", path: "../../libs/MootProductIdentity"),
        .package(name: "EngramLib", path: "../../libs/EngramLib"),
        .package(path: "../../libs/SubstrateML"),
        .package(name: "PersistenceKit", path: "../PersistenceKit"),
        // IntellectusLib is the zero-dep telemetry floor. SynapseKit emits
        // search and insert metrics via Intellectus.report(_:), which is a
        // no-op when monitoring is disabled (the default). Off-path cost:
        // one Atomic<Bool> load + branch (~1 ns). No lock on the off-path.
        // Repository-owned dependencies use local package paths.
        .package(name: "IntellectusLib", path: "../../libs/IntellectusLib"),
        // Shared int8 codec and vector operations for optional RI representations.
        .package(path: "../../libs/SubstrateKernel"),
    ],
    targets: [
        .target(
            name: "SynapseKitSchemaMigrations",
            dependencies: [
                "SynapseKit",
                .product(name: "PersistenceKit", package: "PersistenceKit"),
                .product(name: "PersistenceKitSchemaMigrations", package: "PersistenceKit"),
            ]
        ),
        .testTarget(
            name: "SynapseKitSchemaMigrationsIntegrationTests",
            dependencies: [
                "SynapseKitSchemaMigrations",
                "SynapseKit",
                .product(name: "PersistenceKit", package: "PersistenceKit"),
                .product(name: "PersistenceKitSchemaMigrations", package: "PersistenceKit"),
                .product(name: "PersistenceKitSQLite", package: "PersistenceKit"),
            ],
            path: "Tests/Integration/SynapseKitSchemaMigrationsIntegrationTests"
        ),
        .target(
            name: "SynapseKit",
            dependencies: [
                .product(name: "MootProductIdentity", package: "MootProductIdentity"),
                "EngramLib",
                "SubstrateML", "SubstrateKernel",
                .product(name: "PersistenceKit", package: "PersistenceKit"),
                "IntellectusLib",
            ]
        ),
        .testTarget(
            name: "SynapseKitTests",
            dependencies: [
                "SynapseKit",
                .product(name: "PersistenceKitInMemory", package: "PersistenceKit"),
                // PersistenceKitSQLite backs the reopen test: only an on-disk estate
                // exercises the SQLite read-back forms (.text id, .text/ISO8601
                // filed_at) that the in-memory backend does not.
                .product(name: "PersistenceKitSQLite", package: "PersistenceKit"),
                // PersistenceKitTestSupport: the WriteHold decorator that holds a
                // VectorStore transaction block open (StoreBlockGateTests).
                .product(name: "PersistenceKitTestSupport", package: "PersistenceKit"),
                "IntellectusLib",
                "SubstrateKernel",
            ]
        ),
        // Integration group (decision 281): tests that use real files or processes,
        // or compose concurrent tasks and workers, selected with GROUP=integration
        // and skipped by the unit run.
        .testTarget(
            name: "SynapseKitIntegrationTests",
            dependencies: [
                "SynapseKitSchemaMigrations",
                .product(name: "PersistenceKitSchemaMigrations", package: "PersistenceKit"),
                "SynapseKit",
                .product(name: "PersistenceKitInMemory", package: "PersistenceKit"),
                // The on-disk estates of SharedResidentRecoveryIntegrationTests
                // and the SQLite backend of ShadowMutationTransactionIntegrationTests.
                .product(name: "PersistenceKitSQLite", package: "PersistenceKit"),
                // DecoratedTransaction, the transaction `TapStorage` hands its block.
                .product(name: "PersistenceKitTestSupport", package: "PersistenceKit"),
                // Integration only: the live PostgreSQL v5 -> v7 migration cases
                // (VectorStorePostgreSQLLiveMigrationTests). They are gated on
                // POSTGRES_TEST_URL through the .freshPostgreSQLDatabase trait, a
                // recorded skip when it is unset (a failure when
                // POSTGRES_TEST_REQUIRED is 1).
                .product(name: "PersistenceKitPostgreSQL", package: "PersistenceKit"),
                .product(name: "PersistenceKitPostgreSQLTestSupport", package: "PersistenceKit"),
            ],
            path: "Tests/Integration/SynapseKitIntegrationTests"
        ),
    ]
)
