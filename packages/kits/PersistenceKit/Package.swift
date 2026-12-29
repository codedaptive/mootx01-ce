// swift-tools-version:6.2
//
// Package.swift — PersistenceKit
//
// PersistenceKit is the storage abstraction layer for the GeniusLocus
// substrate. It provides typed row, blob, and audit log I/O over
// swappable backends (SQLite, PostgreSQL, InMemory for tests).
//
// PersistenceKit owns no vector-search engine. Dense-embedding k-NN
// lives solely in SynapseKit (SynapseKit-owned vector search persistencekit-vector-contract-
// correction). Every backend instead guarantees the ACCOMMODATION
// contract: it accommodates vector workloads' storage needs (vector-
// payload round-trip, bulk hydration, count, delete) through the
// general RowStore / BlobStore surfaces.
//
// Design per the PersistenceKit storage surface.
// Eleven-kit graph per current kit ownership.
//
// cp-persistencekit-report (2026-06-06): added IntellectusLib as a
// package dependency so the PersistenceKit core target can emit
// storage-health metrics via Intellectus.report(_:). IntellectusLib is
// the zero-dep telemetry floor; adding it here is strictly
// downstream→upstream (PersistenceKit → IntellectusLib), no cycle.
// Authority: in-repository dependency direction +
//            MANAGER_1.0_PLAN §4 (P2 self-report coverage for PersistenceKit).

import PackageDescription
import Foundation

let package = Package(
    name: "PersistenceKit",
    platforms: [
        .macOS("27.0"),
        .iOS("27.0"),
    ],
    products: [
        .library(name: "PersistenceKit", targets: ["PersistenceKit"]),
        .library(name: "PersistenceKitSchemaMigrations", targets: ["PersistenceKitSchemaMigrations"]),
        .library(name: "PersistenceKitInMemory", targets: ["PersistenceKitInMemory"]),
        .library(name: "PersistenceKitSQLite", targets: ["PersistenceKitSQLite"]),
        .library(name: "PersistenceKitPostgreSQL", targets: ["PersistenceKitPostgreSQL"]),
        // Replication primitive (§5 full-snapshot flush/hydrate).
        // Depends only on the core PersistenceKit protocol surface — no backend
        // target gains a dependency on this library.
        .library(name: "PersistenceKitReplication", targets: ["PersistenceKitReplication"]),
        // Test-support: faulting Storage/RowStore decorator for fail-closed
        // pre-read tests and per-test scratch directories. Exported for test
        // targets in this package and downstream packages; not imported by
        // production targets.
        .library(name: "PersistenceKitTestSupport", targets: ["PersistenceKitTestSupport"]),
        // Test-support: SQLite initialisation-seam forwarding and InMemoryDatabaseKeyStore.
        // Test targets opt into the SQLite/EstateEncryption dependencies separately
        // from PersistenceKitTestSupport. Content is DEBUG-only; Release is empty.
        .library(name: "PersistenceKitSQLiteTestSupport", targets: ["PersistenceKitSQLiteTestSupport"]),
        // Test-support for live PostgreSQL tests (ruling R-26): one throwaway
        // database per test, created and dropped over an admin connection.
        // Test targets only. Separate from PersistenceKitTestSupport so its
        // consumers do not take on PostgreSQL, and so a package's PostgreSQL
        // tests need not declare the driver themselves.
        .library(name: "PersistenceKitPostgreSQLTestSupport", targets: ["PersistenceKitPostgreSQLTestSupport"]),
    ],
    dependencies: [
        .package(name: "MootProductIdentity", path: "../../libs/MootProductIdentity"),
        // The vendored SQLCipher engine, a library of its own below PersistenceKit
        // and EstateEncryption (ruling R-43).
        .package(name: "SQLCipher", path: "../../libs/SQLCipher"),
        // EstateEncryption: the estate file classification the SQLite open
        // decides from (rulings R-32, R-38, R-43 item 3). It depends only on
        // SQLCipher, so PersistenceKit sits above it with no cycle, as the
        // Rust port has it.
        .package(name: "EstateEncryption", path: "../../libs/EstateEncryption"),
        .package(path: "../../libs/SubstrateTypes"),
        .package(url: "https://github.com/vapor/postgres-nio.git", from: "1.21.0"),
        // swift-nio-ssl: provides NIOSSLContext for PostgreSQL TLS.
        // Already a transitive dep (postgres-nio requires it); made explicit here
        // so SPM 6 strict mode allows the PersistenceKitPostgreSQL target to import NIOSSL.
        // No new external package is added to the resolved graph.
        .package(url: "https://github.com/apple/swift-nio-ssl.git", from: "2.25.0"),
        // IntellectusLib: zero-dep telemetry floor. PersistenceKit emits DB-layer
        // health metrics (size, WAL, cache, tx stats) via Intellectus.report(_:),
        // which is a no-op when monitoring is disabled (the default). Off-path
        // cost: one Atomic<Bool> load + branch (~1 ns, lock-free). No lock on
        // the off-path. Authority: in-repository dependency direction.
        .package(name: "IntellectusLib", path: "../../libs/IntellectusLib"),
    ],
    targets: [
        .target(
            name: "PersistenceKit",
            dependencies: [
                .product(name: "EstateEncryption", package: "EstateEncryption"),
                .product(name: "MootProductIdentity", package: "MootProductIdentity"),
                "SubstrateTypes",
                "IntellectusLib",
            ],
            path: "Sources/PersistenceKit"
        ),

        // Backends.
        .target(
            name: "PersistenceKitInMemory",
            dependencies: ["PersistenceKit", "SubstrateTypes"],
            path: "Sources/PersistenceKitInMemory"
        ),
        // sqlite3_db_config is variadic and cannot be called from Swift. The C
        // wrapper uses the same vendored SQLCipher headers and engine as SQLite.
        .target(
            name: "PersistenceKitSQLiteConfig",
            dependencies: [.product(name: "SQLCipher", package: "SQLCipher")],
            path: "Sources/PersistenceKitSQLiteConfig",
            publicHeadersPath: "include"
        ),
        .target(
            name: "PersistenceKitSQLite",
            dependencies: [
                "PersistenceKitSQLiteConfig",
                .product(name: "MootProductIdentity", package: "MootProductIdentity"),
                "PersistenceKit",
                "SubstrateTypes",
                .product(name: "SQLCipher", package: "SQLCipher"),
                .product(name: "EstateEncryption", package: "EstateEncryption"),
            ],
            path: "Sources/PersistenceKitSQLite"
        ),
        .target(
            name: "PersistenceKitPostgreSQL",
            dependencies: [
                "PersistenceKit",
                "SubstrateTypes",
                // The product's OSLog subsystem for the lenient-scan skip log,
                // as the SQLite target uses it (already in this package graph).
                .product(name: "MootProductIdentity", package: "MootProductIdentity"),
                .product(name: "PostgresNIO", package: "postgres-nio"),
                // NIOSSL: explicit dep to enable TLS context construction in
                // PostgreSQLPool.makeTLSContext(). swift-nio-ssl is already a
                // transitive dependency (PostgresNIO depends on it), so this adds
                // no new external package to the resolved graph — it only makes
                // the existing dep explicit as required by SPM 6 strict mode.
                .product(name: "NIOSSL", package: "swift-nio-ssl"),
            ],
            path: "Sources/PersistenceKitPostgreSQL"
        ),

        // Replication primitive (§5).
        // NET-NEW module — no existing target gains a dependency on it.
        // Rationale: in-repository dependency direction permits controlled
        // intra-repo dependency additions when a recorded architectural decision requires it.
        .target(
            name: "PersistenceKitReplication",
            dependencies: [
                .product(name: "MootProductIdentity", package: "MootProductIdentity"),
                "PersistenceKit",
                "SubstrateTypes",
            ],
            path: "Sources/PersistenceKitReplication"
        ),

        .target(
            name: "PersistenceKitSchemaMigrations",
            dependencies: [
                "PersistenceKitInMemory",
                "PersistenceKit", "PersistenceKitSQLite", "PersistenceKitPostgreSQL",
                .product(name: "PostgresNIO", package: "postgres-nio"),
            ],
            path: "Sources/PersistenceKitSchemaMigrations"
        ),
        .target(
            name: "PersistenceKitSchemaMigrationsTestSupport",
            dependencies: [
                "PersistenceKitSchemaMigrations", "PersistenceKit", "PersistenceKitSQLite",
                "PersistenceKitTestSupport", "PersistenceKitSQLiteConfig", "SubstrateTypes",
                .product(name: "SQLCipher", package: "SQLCipher"),
            ],
            path: "Tests/PersistenceKitSchemaMigrationsTestSupport",
            resources: [.copy("../Conformance")]
        ),
        .testTarget(
            name: "PersistenceKitSchemaMigrationsTests",
            dependencies: [
                "PersistenceKitInMemory",
                "PersistenceKitSchemaMigrationsTestSupport",
                "PersistenceKitSchemaMigrations", "PersistenceKit", "PersistenceKitPostgreSQL",
                "PersistenceKitSQLite", "PersistenceKitSQLiteTestSupport", "PersistenceKitTestSupport",
                "PersistenceKitSQLiteConfig", .product(name: "SQLCipher", package: "SQLCipher"),
                "PersistenceKitPostgreSQLTestSupport", "PersistenceKitConformance", "SubstrateTypes",
            ],
            path: "Tests/PersistenceKitSchemaMigrationsTests"
        ),
        .testTarget(
            name: "PersistenceKitTests",
            dependencies: ["PersistenceKit", "SubstrateTypes"],
            path: "Tests/PersistenceKitTests"
        ),
        .target(
            name: "PersistenceKitConformance",
            dependencies: ["PersistenceKit", "SubstrateTypes"],
            path: "Tests/PersistenceKitConformance"
        ),
        // Test-support target: faulting Storage/RowStore decorator and scratch directories.
        // A library under Tests/ lets this package's and downstream packages'
        // test targets share helpers without a production-target dependency.
        .target(
            name: "PersistenceKitTestSupport",
            dependencies: ["PersistenceKit"],
            path: "Tests/PersistenceKitTestSupport"
        ),
        // DEBUG-only initialisation-seam forwarding and InMemoryDatabaseKeyStore.
        // Uses SQLite's package item-backend seam to run its real key-store logic.
        .target(
            name: "PersistenceKitSQLiteTestSupport",
            dependencies: [
                .product(name: "SQLCipher", package: "SQLCipher"),
                "PersistenceKit",
                "PersistenceKitSQLite",
                .product(name: "EstateEncryption", package: "EstateEncryption"),
            ],
            path: "Tests/PersistenceKitSQLiteTestSupport"
        ),
        .target(
            name: "PersistenceKitPostgreSQLTestSupport",
            dependencies: [
                "PersistenceKit", "SubstrateTypes",
                "PersistenceKitPostgreSQL",
                .product(name: "PostgresNIO", package: "postgres-nio"),
            ],
            path: "Tests/PersistenceKitPostgreSQLTestSupport"
        ),
        .testTarget(
            name: "PersistenceKitConformanceTests",
            dependencies: ["PersistenceKit", "PersistenceKitConformance", "SubstrateTypes"],
            path: "Tests/PersistenceKitConformanceTests"
        ),
        .testTarget(
            name: "PersistenceKitInMemoryTests",
            dependencies: [
                "PersistenceKit",
                "PersistenceKitInMemory",
                "PersistenceKitConformance",
                "SubstrateTypes",
                // IntellectusLib for telemetry isolation tests (GlobalTestLock + CapturingSink).
                "IntellectusLib",
            ],
            path: "Tests/PersistenceKitInMemoryTests"
        ),
        .testTarget(
            name: "PersistenceKitSQLiteTests",
            dependencies: [
                "PersistenceKit",
                "PersistenceKitSQLite",
                "PersistenceKitSQLiteConfig",
                // PersistenceKitInMemory: TransactionBoundaryTests contrasts the SQLite
                // transaction seam against the in-memory backend's no-op path, using
                // InMemoryStorage as a comparison backend. Pre-existing implicit dep —
                // made explicit here to fix the linker failure on SPM 6 strict mode.
                // (MX-TAB-1 surfaced this.)
                "PersistenceKitInMemory",
                "PersistenceKitConformance",
                "SubstrateTypes",
                // SQLCipher: CorruptReadBackTests opens the raw DB file via the
                // C API, so it links the same vendored engine (not system SQLite3).
                .product(name: "SQLCipher", package: "SQLCipher"),
                // IntellectusLib for telemetry isolation tests (GlobalTestLock + CapturingSink).
                "IntellectusLib",
                // The per-test scratch directory trait.
                "PersistenceKitTestSupport",
                "PersistenceKitSQLiteTestSupport",
                // EstateEncryption: PreEncryptionOrphanGuardTests calls the published
                // guard, EstateEncryptionMigrator.checkPreEncryptionOrphan(at:), directly.
                .product(name: "EstateEncryption", package: "EstateEncryption"),
            ],
            path: "Tests/PersistenceKitSQLiteTests"
        ),
        .testTarget(
            name: "PersistenceKitPostgreSQLTests",
            dependencies: [
                "PersistenceKit", "PersistenceKitPostgreSQL", "PersistenceKitPostgreSQLTestSupport",
                "PersistenceKitConformance", "SubstrateTypes",
            ],
            path: "Tests/PersistenceKitPostgreSQLTests"
        ),
        // §9 conformance suite for the replication primitive.
        // Runs against InMemory↔InMemory and InMemory↔SQLite backend pairs.
        .testTarget(
            name: "PersistenceKitReplicationTests",
            dependencies: [
                "PersistenceKit",
                "PersistenceKitReplication",
                "PersistenceKitInMemory",
                "PersistenceKitSQLite",
                "SubstrateTypes",
                // SQLCipher: IncrementalReplicationTests opens the raw DB via the
                // C API, so it links the same vendored engine (not system SQLite3).
                .product(name: "SQLCipher", package: "SQLCipher"),
                // The per-test scratch directory trait.
                "PersistenceKitTestSupport",
            ],
            path: "Tests/PersistenceKitReplicationTests"
        ),
        // MX-TAB-1 dataset store test suite.
        // Runs round-trip tests against both SQLite and InMemory backends, covering
        // the five DatasetStore verbs, identifier validation, column stats, PK
        // pre-sort, the default-throw feature gate, and BINARY collation parity.
        .testTarget(
            name: "PersistenceKitDatasetTests",
            dependencies: [
                "PersistenceKit",
                "PersistenceKitInMemory",
                "PersistenceKitSQLite",
                "SubstrateTypes",
                // SQLCipher: SQLiteStorage requires it (SQLiteBackend uses the vendored engine).
                .product(name: "SQLCipher", package: "SQLCipher"),
                // The per-test scratch directory trait.
                "PersistenceKitTestSupport",
            ],
            path: "Tests/PersistenceKitDatasetTests"
        ),
    ]
)

// Keep integration-only PostgreSQL fixtures out of unit builds as well as runs.
if ProcessInfo.processInfo.environment["GROUP"] == "integration" {
    package.targets.append(.testTarget(
        name: "PersistenceKitIntegrationTests",
        dependencies: [
            "PersistenceKitSchemaMigrationsTestSupport", "PersistenceKitSQLiteConfig", "SubstrateTypes",
            "PersistenceKit", "PersistenceKitSQLite", "PersistenceKitTestSupport",
            "PersistenceKitSQLiteTestSupport",
            "PersistenceKitPostgreSQL", "PersistenceKitPostgreSQLTestSupport",
            "PersistenceKitConformance", "PersistenceKitSchemaMigrations",
            .product(name: "SQLCipher", package: "SQLCipher"),
        ],
        path: "Tests/Integration/PersistenceKitIntegrationTests"
    ))
}
