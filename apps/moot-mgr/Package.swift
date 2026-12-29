// swift-tools-version:6.2
//
// Package.swift — moot-mgr
//
// moot-mgr is the standalone observer/manager process for the MOOTx01
// telemetry pipeline (Manager 1.0).
//
// What it is:
//   A PURE OBSERVER. It never hosts an estate DB. It owns the central
//   ObserverSink StatsStore (SQLite), the global monitoring on/off switch
//   (the flag row in the store), and the retention window. Consumers
//   (ARIA_MCP and other hosts) host their own estates and, when the flag is on,
//   write their dropbox rows directly into this store.
//
// What lives here:
//   MootManager (library)  — the manager core: store ownership, the on/off
//                            control, the retention loop, and the read/status
//                            surface. Testable without spawning a process.
//   moot-mgr (executable)  — the thin CLI entry point: parses the subcommand
//                            (monitoring on|off|status, retention run, status)
//                            and drives MootManager.
//
// This is an APP (peer to the ARIA surfaces). This Swift package is the macOS
// build. The macOS menu-bar shell is not in this package, so the executable is
// CLI only.
//
//   GeniusLocusKit and PersistenceKitInMemory back the admin plane. The resident
//   host hosts and provisions estates through GLK's provision / quiesce / drain /
//   mountState surface (EstateProvision.swift / EstateLifecycle.swift), creating
//   real MOOTs and running their lifecycle through the substrate, never a
//   side-door DB file (MOOT_MGR SPEC §16). InMemory provisions volatile estates
//   without touching the filesystem (MOOT_MGR SPEC §16, Backends).
//   Layering: moot-mgr is a top-level APP depending on a KIT (downstream→upstream)
//   — no inversion. No external (third-party) Swift dependencies are introduced.
//
// Platform floor: macOS 27 / iOS 27, as declared in `platforms` below. It matches
// the ObserverSink, IntellectusLib and PersistenceKit floors (all 27.0).
// The package builds on Apple platforms only: the core uses OSLog, CryptoKit and CommonCrypto.

import PackageDescription
import Foundation

let group = ProcessInfo.processInfo.environment["GROUP"]

var targets: [Target] = [
        // GenStaticAssets build-tool plugin: auto-regenerates StaticAssets.swift
        // from DashboardAssets/ before every build so the binary always serves
        // the latest assets. Applied to the MootManager target below.
        .plugin(
            name: "GenStaticAssets",
            capability: .buildTool(),
            path: "Plugins/GenStaticAssets"
        ),
        .target(
            name: "MootManager",
            dependencies: [
                .product(name: "MootProductIdentity", package: "MootProductIdentity"),
                .product(name: "ObserverSink", package: "ObserverSink"),
                .product(name: "IntellectusLib", package: "IntellectusLib"),
                .product(name: "PersistenceKit", package: "PersistenceKit"),
                .product(name: "PersistenceKitSQLite", package: "PersistenceKit"),
                .product(name: "PersistenceKitInMemory", package: "PersistenceKit"),
                .product(name: "GeniusLocusKit", package: "GeniusLocusKit"),
                .product(name: "LoopbackHTTP", package: "LoopbackHTTP"),
                .product(name: "LatticeLib", package: "LatticeLib"),
                .product(name: "AriaLexiconLib", package: "AriaLexiconLib"),
                .product(name: "CognitionKit", package: "CognitionKit"),
                .product(name: "AriaMCPWire", package: "AriaMcpKit"),
                .product(name: "ServingLib", package: "ServingLib"),
            ],
            path: "Sources/MootManager",
            // DashboardAssets/ holds the EDITABLE source of the read-plane web UI
            // (index.html, app.css, app.js, modules/, and app.parts, the list of
            // parts the served app.js joins) plus the generator that composes
            // and embeds them into StaticAssets.swift.
            // DashboardAssets/ is excluded — those files are not Swift sources.
            // StaticAssets.swift is excluded from the source tree here because the
            // GenStaticAssets plugin (prebuildCommand) generates a fresh copy into
            // the plugin work directory on every build, which SPM auto-compiles as
            // part of this target. The source-tree copy is kept in git as a reference
            // for the CI lint gate (make check-static-assets) but not compiled
            // directly — the plugin-generated copy is what goes into the binary.
            // SPM's sandbox prevents prebuildCommand from writing back to the source
            // tree, so the work-directory pattern is the correct sandbox-safe
            // approach for Swift 6.2.
            exclude: ["DashboardAssets", "StaticAssets.swift"],
            plugins: [.plugin(name: "GenStaticAssets")]
        ),
        .executableTarget(
            name: "moot-mgr",
            dependencies: [
                "MootManager",
            ],
            path: "Sources/moot-mgr"
        ),
        // Test-support target: the helpers the test groups share (test hosts and
        // admins over in-memory key custody, FakeFDCFacts, shared fixtures). A
        // library under Tests/, not a product; its helpers stay internal and the
        // test targets reach them through `@testable import MootManagerTestSupport`.
        .target(
            name: "MootManagerTestSupport",
            dependencies: [
                "MootManager",
                .product(name: "PersistenceKit", package: "PersistenceKit"),
                .product(name: "PersistenceKitSQLite", package: "PersistenceKit"),
                // InMemoryDatabaseKeyStore for R-326 tests; DEBUG-only test support.
                .product(name: "PersistenceKitSQLiteTestSupport", package: "PersistenceKit"),
                .product(name: "GeniusLocusKit", package: "GeniusLocusKit"),
            ],
            path: "Tests/MootManagerTestSupport"
        ),
        .testTarget(
            name: "MootManagerTests",
            dependencies: [
                "MootManager",
                "MootManagerTestSupport",
                .product(name: "ObserverSink", package: "ObserverSink"),
                .product(name: "PersistenceKit", package: "PersistenceKit"),
                // InMemoryDatabaseKeyStore for R-326 tests; DEBUG-only test support.
                .product(name: "PersistenceKitSQLiteTestSupport", package: "PersistenceKit"),
                .product(name: "GeniusLocusKit", package: "GeniusLocusKit"),
                .product(name: "LatticeLib", package: "LatticeLib"),
            ],
            path: "Tests/MootManagerTests"
        ),
]
// moot-test exports GROUP for group runs and unsets it for unit, so a unit run never declares or compiles this target.
if group == "integration" {
    // Tests that start a resident host or a manager store, provision estates
    // through GLK, open a socket or spawn a process are integration by path
    // (Tests/Integration/, S-456).
    targets.append(.testTarget(
        name: "MootManagerIntegrationTests",
        dependencies: [
            "MootManager",
            "MootManagerTestSupport",
            .product(name: "MootProductIdentity", package: "MootProductIdentity"),
            .product(name: "ObserverSink", package: "ObserverSink"),
            .product(name: "IntellectusLib", package: "IntellectusLib"),
            .product(name: "PersistenceKit", package: "PersistenceKit"),
            .product(name: "PersistenceKitSQLite", package: "PersistenceKit"),
            .product(name: "PersistenceKitSQLiteTestSupport", package: "PersistenceKit"),
            .product(name: "GeniusLocusKit", package: "GeniusLocusKit"),
        ],
        path: "Tests/Integration/MootManagerIntegrationTests"
    ))
}
// Validation group: a measurement against a target (the R-190 total proxy deadline's
// elapsed time, and SystemLaunchctl's timeout against its 10 s bound); moot-test exports
// GROUP for group runs and unsets it for unit, so a unit run never declares or compiles
// this target.
if group == "validation" {
    targets.append(.testTarget(
        name: "MootManagerValidationTests",
        dependencies: ["MootManager", "MootManagerTestSupport"],
        path: "Tests/Validation/MootManagerValidationTests"
    ))
}

let package = Package(
    name: "moot-mgr",
    platforms: [
        .macOS("27.0"),
        .iOS("27.0"),
    ],
    products: [
        .library(name: "MootManager", targets: ["MootManager"]),
        .executable(name: "moot-mgr", targets: ["moot-mgr"]),
    ],
    dependencies: [
        .package(name: "MootProductIdentity", path: "../../packages/libs/MootProductIdentity"),
        // ObserverSink: StatsStore (the central stats store), PersistenceStatsSink,
        // MetricRow/EventRow. The shared observer-sink reused by the manager.
        .package(name: "ObserverSink", path: "../../packages/libs/ObserverSink"),
        // IntellectusLib: Intellectus.setEnabled / StatSample / EventKind — used
        // by the integration-test consumer and the ARIA_MCP wiring.
        .package(name: "IntellectusLib", path: "../../packages/libs/IntellectusLib"),
        // PersistenceKit: Storage protocol, StorageIntrospection, StorageStats.
        // PersistenceKitSQLite: the SQLite backend behind the store (SQLite default).
        // PersistenceKitInMemory: volatile backend for admin-plane InMemory estates.
        .package(name: "PersistenceKit", path: "../../packages/kits/PersistenceKit"),
        // GeniusLocusKit: the composition layer the admin plane drives to provision
        // estates and run their lifecycle (provision/quiesce/drain/mountState).
        .package(name: "GeniusLocusKit", path: "../../packages/kits/GeniusLocusKit"),
        // LoopbackHTTP: the shared zero-dependency loopback HTTP/1.1 server
        // (POSIXSocket, HTTPRequest, HTTPResponse and SSEStream), extracted from this package so the
        // resident mootx01 MCP daemon and moot-mgr share one audited
        // loopback-bind implementation instead of two drifting copies. App→lib
        // (downstream→upstream), no inversion; LoopbackHTTP has zero deps.
        // Permitted per CLAUDE.md "Package.swift / Cargo.toml edits — controlled,
        // not forbidden"; bounded loopback HTTP.
        .package(name: "LoopbackHTTP", path: "../../packages/libs/LoopbackHTTP"),
        // LatticeLib: FDC (Frame-Directed Classification) runtime — surfaces
        // FDC.isAvailable, FDC.dataVersion, LatticeLib.version in the dashboard
        // Capabilities panel. dashboard dependency direction.
        .package(name: "LatticeLib", path: "../../packages/libs/LatticeLib"),
        // AriaLexiconLib: the reified ARIA grammar (Noun, Verb, Adjective,
        // Acceptance matrix) — serves the /api/lexicon endpoint as static
        // JSON. Zero runtime cost; compile-time enum iteration. dashboard dependency direction.
        .package(name: "AriaLexiconLib", path: "../../packages/libs/AriaLexiconLib"),
        // CognitionKit: shippedNeuronKitCapabilities — lists the shipped
        // NeuronKit capabilities that ServerPayload.capabilities reports. dashboard dependency direction.
        .package(name: "CognitionKit", path: "../../packages/kits/CognitionKit"),
        .package(name: "AriaMcpKit", path: "../../packages/kits/AriaMcpKit"),
        .package(name: "ServingLib", path: "../../packages/libs/ServingLib"),
    ],
    targets: targets
)
