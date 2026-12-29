// swift-tools-version:6.2
//
// aria-mcp-server — the standalone reference MCP server (stdio + loopback HTTP).
//
// The thin executable entry point that opens an estate and runs the selected
// transport (stdio by default; HTTP when MOOTX01_HTTP_PORT is set). All server
// logic lives in AriaMcpKit (the AriaMCP library + AriaResident composition
// layer); this package is just the `aria-mcp` binary that wires them together.
// It is the dev/reference server — the same runtime `mootx01 serve` runs by
// linking AriaResident directly. The Apple app (apps/Mootx01-App) launches this
// binary as a managed external server to prove the substrate is shared.
//
// Platforms: macOS 27 / iOS 27 (Apple Silicon), per
// docs/decisions/ADR-029-core-ai-only-floor-27.md.

import PackageDescription

let package = Package(
    name: "aria-mcp-server",
    platforms: [
        .macOS("27.0"),
        .iOS("27.0"),
    ],
    products: [
        .executable(name: "aria-mcp", targets: ["aria-mcp"]),
    ],
    dependencies: [
        .package(
            name: "AriaMcpKit",
            path: "../../packages/kits/AriaMcpKit"
        ),
        .package(
            name: "GeniusLocusKit",
            path: "../../packages/kits/GeniusLocusKit",
            // aria-mcp writes a stamp only for a NEW estate, through
            // GLKMigrationCatalog.createCurrentLayout, and runs
            // GLKMigrationCatalog.prepare only for a stamped PostgreSQL
            // database (it refuses any stamp that is not current). An
            // existing SQLite estate's open is check-only and refuses a
            // non-current stamp; conversion of an existing estate runs only
            // from `mootx01 upgrade` (R-287). The trait still compiles the
            // flat-layout and app-container adoptions that EstateCatalog.open
            // runs for a pre-catalog estate (GeniusLocusKit's Package.swift,
            // MigrationFlatLayoutToCatalog and MigrationAppContainerToCatalog).
            traits: ["MigrationFloor1_0"]
        ),
        .package(name: "LocusKit", path: "../../packages/kits/LocusKit"),
        .package(name: "PersistenceKit", path: "../../packages/kits/PersistenceKit"),
        .package(name: "CorpusKit", path: "../../packages/kits/CorpusKit"),
        .package(name: "SynapseKit", path: "../../packages/kits/SynapseKit"),
        .package(name: "ServingLib", path: "../../packages/libs/ServingLib"),
    ],
    targets: [
        .executableTarget(
            name: "aria-mcp",
            dependencies: [
                // The server logic + resident-daemon composition (AriaMcpKit).
                .product(name: "AriaMCP", package: "AriaMcpKit"),
                .product(name: "AriaResident", package: "AriaMcpKit"),
                .product(name: "GeniusLocusKit", package: "GeniusLocusKit"),
                .product(name: "GeniusLocusKitSchemaMigrations", package: "GeniusLocusKit"),
                .product(name: "LocusKit", package: "LocusKit"),
                .product(name: "PersistenceKit", package: "PersistenceKit"),
                .product(name: "PersistenceKitInMemory", package: "PersistenceKit"),
                // SQLite backend: the estate catalog record's default backend.
                .product(name: "PersistenceKitSQLite", package: "PersistenceKit"),
                // PostgreSQL backend: a catalog record that names a connection string.
                .product(name: "PersistenceKitPostgreSQL", package: "PersistenceKit"),
                // Semantic recall wiring for each backend (BM25 + vector).
                .product(name: "CorpusKit", package: "CorpusKit"),
                // CorpusKitProviders supplies concrete embedding providers and the
                // estate-wide default ensemble, CorpusEnsemble.defaultEnsemble():
                // Random Indexing. GeniusLocusKit owns scoped LSA bases.
                // Dependency per in-repository dependency direction; the
                // server is downstream of the providers, no layering inversion.
                .product(name: "CorpusKitProviders", package: "CorpusKit"),
                .product(name: "SynapseKit", package: "SynapseKit"),
            ],
            path: "Sources/aria-mcp"
        ),
        // Integration tests: the server's storage composition in process, full
        // startups of the built aria-mcp binary, and the PostgreSQL reopen test,
        // live only when POSTGRES_TEST_URL is set.
        .testTarget(
            name: "aria-mcpIntegrationTests",
            dependencies: [
                "aria-mcp",
                .product(name: "GeniusLocusKit", package: "GeniusLocusKit"),
                .product(name: "GeniusLocusKitSchemaMigrations", package: "GeniusLocusKit"),
                // LocusKit needed for LocusKit.Estate.create and OwnerCredentials in the
                // format-stamp estate fixtures.
                .product(name: "LocusKit", package: "LocusKit"),
                .product(name: "PersistenceKit", package: "PersistenceKit"),
                .product(name: "PersistenceKitSQLite", package: "PersistenceKit"),
                .product(name: "AriaMCP", package: "AriaMcpKit"),
                .product(name: "ServingLib", package: "ServingLib"),
                // PersistenceKitPostgreSQL needed for PostgreSQLStorage, the type
                // `postgreSQLStorage(connectionString:)` returns and the live PostgreSQL
                // reopen test reads `configuration` from.
                .product(name: "PersistenceKitPostgreSQL", package: "PersistenceKit"),
                // PersistenceKitPostgreSQLTestSupport (test targets only): the
                // `.freshPostgreSQLDatabase` trait and PostgreSQLTestDatabase give the
                // live PostgreSQL reopen test a database of its own; it carries the
                // driver, so this package declares none.
                .product(name: "PersistenceKitPostgreSQLTestSupport", package: "PersistenceKit"),
            ],
            path: "Tests/Integration/aria-mcpIntegrationTests"
        ),
        // The command-line surface and the estate-selection, charter-seeding and
        // frozen-refusal helpers. The argument tests pin the command-line shapes.
        .testTarget(
            name: "aria-mcpTests",
            dependencies: [
                "aria-mcp",
                .product(name: "GeniusLocusKit", package: "GeniusLocusKit"),
                .product(name: "GeniusLocusKitSchemaMigrations", package: "GeniusLocusKit"),
                .product(name: "LocusKit", package: "LocusKit"),
                .product(name: "PersistenceKit", package: "PersistenceKit"),
                .product(name: "PersistenceKitInMemory", package: "PersistenceKit"),
                .product(name: "AriaMCP", package: "AriaMcpKit"),
            ],
            path: "Tests/aria-mcpTests"
        ),
    ]
)
