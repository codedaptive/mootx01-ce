// swift-tools-version: 6.2
// LocusKit — Loci databases for MOOTx01.
//
// Apple platforms (macOS 27 / iOS 27). Storage is provided by
// PersistenceKit: LocusKit declares its schema in PersistenceKit primitives
// and persists through the Storage protocol rather than the raw
// SQLite3 C API. The concrete backend is injected by the caller;
// tests use SQLite, in-memory and, env-gated, PostgreSQL storage.
// Logging uses Apple OSLog with the fleet subsystem "com.mootx01.kit".
//
// LocusKit composes — it does not inherit. DrawerStore is the public
// actor surface over the storage primitives: drawer/tunnel/diary/
// kg_fact value types, the LocusKitError enum, the LocusKitSchema
// declaration, and the actor itself.
//
// Embedding generation, vector retrieval, the search pipeline, the
// directory walker, and the MCP server are out of scope here.
//
// Repository-owned dependencies use local package paths. IntellectusLib
// supplies self-report telemetry.

import PackageDescription
import Foundation

let group = ProcessInfo.processInfo.environment["GROUP"]

var targets: [Target] = [
        .target(
            name: "LocusKit",
            dependencies: [
                .product(name: "MootProductIdentity", package: "MootProductIdentity"),
                .product(name: "SubstrateLib", package: "SubstrateLib"),
                .product(name: "SubstrateTypes", package: "SubstrateTypes"),
                .product(name: "SubstrateKernel", package: "SubstrateKernel"),
                .product(name: "SubstrateML", package: "SubstrateML"),
                .product(name: "EngramLib", package: "EngramLib"),
                .product(name: "PersistenceKit", package: "PersistenceKit"),
                "IntellectusLib",
                .product(name: "LatticeLib", package: "LatticeLib"),
            ],
            path: "Sources/LocusKit"
        ),
        .target(
            name: "LocusKitSchemaMigrations",
            dependencies: [
                "LocusKit",
                .product(name: "PersistenceKit", package: "PersistenceKit"),
                .product(name: "PersistenceKitSchemaMigrations", package: "PersistenceKit"),
                .product(name: "MootProductIdentity", package: "MootProductIdentity"),
                .product(name: "SubstrateTypes", package: "SubstrateTypes"),
            ],
            path: "Sources/LocusKitSchemaMigrations"
        ),
        .testTarget(
            name: "LocusKitSchemaMigrationsTests",
            dependencies: [
                "LocusKitSchemaMigrations", "LocusKit",
                .product(name: "PersistenceKit", package: "PersistenceKit"),
                .product(name: "PersistenceKitSchemaMigrations", package: "PersistenceKit"),
                .product(name: "PersistenceKitSQLite", package: "PersistenceKit"),
                .product(name: "PersistenceKitInMemory", package: "PersistenceKit"),
                .product(name: "SubstrateTypes", package: "SubstrateTypes"),
            ],
            path: "Tests/LocusKitSchemaMigrationsTests"
        ),
        .target(
            name: "LocusKitEstateFixture",
            dependencies: [
                .product(name: "MootProductIdentity", package: "MootProductIdentity"),
                "LocusKit",
                .product(name: "PersistenceKit", package: "PersistenceKit"),
                .product(name: "PersistenceKitSQLite", package: "PersistenceKit"),
            ],
            path: "Sources/LocusKitEstateFixture"
        ),
        .testTarget(
            name: "LocusKitTests",
            dependencies: [
                "LocusKit",
                .product(name: "PersistenceKitSQLite", package: "PersistenceKit"),
                .product(name: "PersistenceKitInMemory", package: "PersistenceKit"),
                // Test-only: the live PostgreSQL container-fingerprint cases
                // (ContainerFingerprintStorePostgreSQLTests, gated on
                // POSTGRES_TEST_URL; LOCUSKIT_SPEC B-7b). As QueueKit's test
                // target carries it; the LocusKit library does not.
                .product(name: "PersistenceKitPostgreSQL", package: "PersistenceKit"),
                "IntellectusLib",
            ],
            path: "Tests/LocusKitTests"
        ),
        // Regenerates the checked-in Rust fixture artifact. Deliberately NOT a
        // product: it ships in nothing and exists so the binary artifact under
        // rust/tests/fixtures can always be rebuilt instead of rotting.
        //   swift run EstateFixtureEmit <output-directory>
        .executableTarget(
            name: "EstateFixtureEmit",
            dependencies: ["LocusKitEstateFixture"],
            path: "Sources/EstateFixtureEmit"
        ),
        .testTarget(
            name: "LocusKitEstateFixtureTests",
            dependencies: [
                "LocusKitEstateFixture",
                "LocusKit",
                .product(name: "PersistenceKitSQLite", package: "PersistenceKit"),
            ],
            path: "Tests/LocusKitEstateFixtureTests"
        ),
]
if group == "integration" {
    targets.append(.testTarget(
        name: "LocusKitIntegrationTests",
        dependencies: [
            "LocusKit", "LocusKitSchemaMigrations",
            .product(name: "PersistenceKitSchemaMigrations", package: "PersistenceKit"),
            .product(name: "PersistenceKit", package: "PersistenceKit"),
            .product(name: "PersistenceKitSQLite", package: "PersistenceKit"),
            .product(name: "PersistenceKitInMemory", package: "PersistenceKit"),
            .product(name: "SubstrateTypes", package: "SubstrateTypes"),
            .product(name: "PersistenceKitPostgreSQL", package: "PersistenceKit"),
            .product(name: "PersistenceKitPostgreSQLTestSupport", package: "PersistenceKit"),
        ],
        path: "Tests/Integration/LocusKitIntegrationTests"
    ))
    targets.append(.testTarget(
        name: "LocusKitSchemaMigrationsIntegrationTests",
        dependencies: [
            "LocusKitSchemaMigrations", "LocusKit",
            .product(name: "PersistenceKit", package: "PersistenceKit"),
            .product(name: "PersistenceKitSchemaMigrations", package: "PersistenceKit"),
            .product(name: "PersistenceKitSQLite", package: "PersistenceKit"),
            .product(name: "PersistenceKitInMemory", package: "PersistenceKit"),
            .product(name: "SubstrateTypes", package: "SubstrateTypes"),
        ],
        path: "Tests/Integration/LocusKitSchemaMigrationsIntegrationTests"
    ))
}
// Tests/Validation/ selects the validation group (scripts/moot-test).
// A validation test measures: here, the cost of the span-encode debt reads.
// moot-test exports GROUP for group runs and unsets it for unit, so a unit run never declares or compiles this target.
if group == "validation" {
    targets.append(.testTarget(
        name: "LocusKitValidationTests",
        dependencies: [
            "LocusKit",
            .product(name: "PersistenceKit", package: "PersistenceKit"),
            .product(name: "PersistenceKitSQLite", package: "PersistenceKit"),
            .product(name: "SubstrateTypes", package: "SubstrateTypes"),
        ],
        path: "Tests/Validation/LocusKitValidationTests"
    ))
}

let package = Package(
    name: "LocusKit",
    platforms: [
        .macOS("27.0"),
        .iOS("27.0"),
    ],
    products: [
        .library(
            name: "LocusKit",
            targets: ["LocusKit"]
        ),
        .library(name: "LocusKitSchemaMigrations", targets: ["LocusKitSchemaMigrations"]),
        .library(
            name: "LocusKitEstateFixture",
            targets: ["LocusKitEstateFixture"]
        ),
    ],
    dependencies: [
        .package(name: "MootProductIdentity", path: "../../libs/MootProductIdentity"),
        .package(name: "SubstrateLib", path: "../../libs/SubstrateLib"),
        .package(path: "../../libs/SubstrateTypes"),
        .package(path: "../../libs/SubstrateKernel"),
        .package(path: "../../libs/SubstrateML"),
        // EngramLib supplies the chest placement key (`ChestPlacement`,
        // `MortonKey`; ADR-026, spec § 12). A lib below the kits, no cycle.
        .package(path: "../../libs/EngramLib"),
        .package(name: "PersistenceKit", path: "../PersistenceKit"),
        // IntellectusLib is the zero-dep telemetry floor. LocusKit emits
        // path, recall, and KG-fact operation metrics via Intellectus.report(_:),
        // which is a no-op when monitoring is disabled (the default).
        // Off-path cost: one Atomic<Bool> load + branch (~1 ns). No lock on the
        // off-path. Repository-owned dependencies use local package paths.
        .package(name: "IntellectusLib", path: "../../libs/IntellectusLib"),
        // LatticeLib supplies QIDClosure: the pinned Q-ID taxonomic-closure
        // surface DrawerFingerprint hashes into the lattice-block
        // `qidClosureHash` slot (mission #7b). LatticeLib is a libs/ library
        // that imports no substrate kit — the edge is strictly downstream→
        // upstream (kit → lib), no cycle. Authority:
        // in-repository dependency direction (the #7 feature requires it).
        .package(name: "LatticeLib", path: "../../libs/LatticeLib"),
    ],
    targets: targets
)
