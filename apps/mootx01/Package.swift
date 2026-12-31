// swift-tools-version:6.2
//
// Community Edition manifest — the mootx01 unified CLI binary (CE subset).
//
// This file is the authoritative CE package declaration for apps/mootx01.
// It is maintained by EE and published to CE through the edition publication
// contract; CE never receives Package.swift directly (that file is
// EDITION-SURFACE — each edition owns its copy).
//
// WHAT IS EXCLUDED vs Package.swift:
//   • MootDaemonFederation target   — federation is a Pro/EE surface
//   • MootDaemonFederationTests     — ships with MootDaemonFederation above
//   • MootProductDock target/tests  — authenticated Pro product attachment
//     (MootProductDockTests, MootProductDockIntegrationTests)
//   • ConvergenceKit dependency     — the sync backend package (EE dependency)
//   • Any CloudKit-dependent target — APNs/CloudKit entitlement is EE-only
//
// WHY: federation and sync are Pro/EE capabilities. The Community daemon ships
// the shared signed-provider substrate (MootDaemonProvider) and the standard
// CLI tooling, but it does not run federation sync sessions. Adding those
// surfaces to CE would publish unreviewed Pro behaviour and would require
// entitlements and server-side infrastructure that CE does not have.
//
// Maintainer note: when Package.swift gains a new SHARED target, add it here
// too. When Package.swift gains a federation/sync target, do NOT add it here.
// The intentional divergences from Package.swift are:
//   • MootDaemonFederation, MootDaemonFederationTests (federation is EE-only)
//   • MootProductDock, MootProductDockTests, MootProductDockIntegrationTests
//     (authenticated Pro attachment, EE-only)
//   • ConvergenceKit package (the sync backend; no CE target depends on it)
// All other targets, packages, and settings must stay in parity with Package.swift.
//
// Binary name: mootx01 (client configs point at it after `mootx01 install`).

import PackageDescription

let package = Package(
    name: "mootx01",
    // macOS 27 is the product floor. Apple Foundation Models fact extraction
    // is a mandatory Apple build dependency, not a runtime-optional package.
    // Linux builds succeed because ServeCommand.swift is guarded with
    // #if os(macOS) — SPM compiles only the cross-platform subcommands
    // (install, uninstall, db, status, query) on Linux.
    platforms: [
        .macOS("27.0"),
        // No iOS entry: iOS targets do not depend on this package. MootDaemonProvider
        // is a macOS-only artifact (SecCode/ServiceManagement); iOS is embedded-only
        // per EstatePlatformCapability.embeddedOnly.
    ],
    products: [
        // The estate-open funnel shared by all command targets.
        .library(name: "MootEstateOpen", targets: ["MootEstateOpen"]),
        .library(name: "MootInstallerCore", targets: ["MootInstallerCore"]),
        .executable(name: "mootx01", targets: ["mootx01"]),
        // The edition-neutral shared signed-provider substrate. Exported as a
        // library product so the Xcode-side sandboxed helper shell
        // (Mootx01-DaemonProviderHelper-macOS, defined in
        // apps/Mootx01-App/project.yml) links the identical module the direct
        // shell below links. There is exactly one module to link, so no
        // parallel copy can exist.
        .library(name: "MootDaemonProvider", targets: ["MootDaemonProvider"]),
        // Shared Community resident composition, exported for the signed
        // sandboxed daemon-helper target in the Apple project.
        .library(name: "MootCommunityDaemon", targets: ["MootCommunityDaemon"]),
        // The thin direct app-like daemon shell. One source file; all behavior
        // lives in MootDaemonProvider so both shells compile the same substance
        .executable(name: "mootx01-daemon", targets: ["mootx01-daemon"]),
        // Dedicated headless contract-test host. It composes the same Community
        // coordinators as production without adding any EE capability.
        .executable(name: "mootx01-daemon-contract-host", targets: ["mootx01-daemon-contract-host"]),
        // mootai, the model worker program (MODELRUNTIMEKIT_SPEC § The model worker
        // program): standalone in this build; mootx01 does not start it yet.
        .executable(name: "mootai", targets: ["mootai"]),
    ],
    dependencies: [
        .package(url: "https://github.com/apple/swift-argument-parser", from: "1.3.0"),
        .package(
            name: "GeniusLocusKit",
            path: "../../packages/kits/GeniusLocusKit",
            traits: ["MigrationFloor1_0", "CrossEncoder"]
        ),
        .package(name: "LocusKit", path: "../../packages/kits/LocusKit"),
        .package(name: "FactExtractionKit", path: "../../packages/kits/FactExtractionKit"),
        .package(name: "LatticeLib", path: "../../packages/libs/LatticeLib"),
        .package(name: "LatticeLibProviders", path: "../../packages/libs/LatticeLib/swift/providers"),
        .package(name: "ContextDistillLib", path: "../../packages/libs/ContextDistillLib"),
        .package(name: "ModelRuntimeKit", path: "../../packages/kits/ModelRuntimeKit"),
        // SynapseKit + SubstrateKernel: the span-encode and vector-reclaim
        // steps of `mootx01 upgrade` write encoder span rows
        // (VectorStore.writeSpanVectors, Int8Vec.quantize) and reclaim the
        // retired dense-family rows (VectorStore.reclaimRetiredVectorRows).
        // Named explicitly so the upgrade wiring stays visible and removable.
        .package(name: "SynapseKit", path: "../../packages/kits/SynapseKit"),
        .package(path: "../../packages/libs/SubstrateKernel"),
        // SubstrateTypes: `EpochMillis.from`, the one Date-to-milliseconds
        // narrowing (UnlockCommand's proof timestamp). Named directly so the
        // dependency stays explicit.
        .package(path: "../../packages/libs/SubstrateTypes"),
        // VaultKit: UpgradeCommand injects DrawerMapping.lineageID into the
        // LocusKit kg_facts identity backfill. The resolver is
        // injected at the app layer because LocusKit sits below VaultKit
        // and must not import it.
        .package(name: "VaultKit", path: "../../packages/kits/VaultKit"),
        .package(name: "ObserverSink", path: "../../packages/libs/ObserverSink"),
        .package(name: "PersistenceKit", path: "../../packages/kits/PersistenceKit"),
        .package(name: "SQLCipher", path: "../../packages/libs/SQLCipher"),
        // EstateEncryption: plaintext-to-encrypted estate conversion and the
        // post-keying cipher check, in one library shared by the product and
        // the benchmark harness.
        .package(name: "EstateEncryption", path: "../../packages/libs/EstateEncryption"),
        .package(name: "AriaMcpKit", path: "../../packages/kits/AriaMcpKit"),
        .package(name: "ServingLib", path: "../../packages/libs/ServingLib"),
        // NeuronKit: DreamCommand constructs DreamingDaemon + seam adapters
        // (EstateDreamingReader, EstateDreamingSink, EstateManifestDreamingPolicyStore)
        // to run the due REM dreaming cycles (ALPHA, THETA, BETA, OMEGA). Required for the dreaming path.
        .package(name: "NeuronKit", path: "../../packages/kits/NeuronKit"),
        // QueueKit: DreamCommand acquires the "dreaming" DrainLease to prevent
        // concurrent dreamers for the same estate. Required for the dreaming path.
        .package(name: "QueueKit", path: "../../packages/kits/QueueKit"),
        // MootProductIdentity: canonical path and product-identity constants
        // used by MootInstallerCore, mootx01, MootDaemonProvider,
        // mootx01-daemon-contract-host, and MootCommunityDaemon. EE carries
        // this package; CE carries the same shared targets that import it.
        .package(name: "MootProductIdentity", path: "../../packages/libs/MootProductIdentity"),
        .package(name: "LoopbackHTTP", path: "../../packages/libs/LoopbackHTTP"),
        // CorpusKit: `mootx01 upgrade` reads the persisted provider basis frames
        // (BasisBlobFrame) against the codec version this binary writes
        // (CorpusKitProviders.basisFormatVersion) to converge the dense lanes.
        .package(name: "CorpusKit", path: "../../packages/kits/CorpusKit"),
        // NOTE: ConvergenceKit is NOT listed here. It is an EE-only dependency
        // (the CloudKit/federation sync backend). MootDaemonFederation imports it
        // in Package.swift; that target and this dependency never flow to CE.
    ],
    targets: [
        .target(
            name: "MootEstateOpen",
            dependencies: [
                .product(name: "GeniusLocusKit", package: "GeniusLocusKit"),
                // PersistenceKit: ServeResidency applies the MOOTX01_RESIDENCY budget
                // to ResidentMemoryLedger, the process-wide ledger admission charges.
                .product(name: "PersistenceKit", package: "PersistenceKit"),
            ],
            path: "Sources/MootEstateOpen"
        ),
        .target(
            name: "MootInstallerCore",
            // Each dependency is here for exactly one reason.
            //
            // EstateEncryption: the plaintext→encrypted conversion. This module
            // keeps only the app-layer seam — the launchd daemon control — and
            // names the library under the spelling the commands use. Key custody
            // and the open posture live in GeniusLocusKit (EstateOpenPosture),
            // not here.
            //
            // MootDaemonProvider: type vocabulary only — ProviderKind
            // and VersionCompatibilityVerdict are the return-type building
            // blocks for ProviderOwnershipProbe. All MAC verification and
            // Keychain access are delegated to the signed bundle subprocess.
            // Layering:
            // MootInstallerCore is downstream; MootDaemonProvider is upstream —
            // a legal directed-acyclic edge per CLAUDE.md "downstream→upstream
            // is legal". No layering inversion: MootDaemonProvider depends only
            // on AriaMcpKit and MootProductIdentity; this edge does not close a cycle.
            dependencies: [
                .product(name: "MootProductIdentity", package: "MootProductIdentity"),
                .product(name: "EstateEncryption", package: "EstateEncryption"),
                // The installer's tiered permission default reads the
                // mutation-tool inventory from AriaMCP (ToolMutationInventory),
                // the same tables the frozen serve posture refuses. AriaMCP is
                // already reachable transitively through MootDaemonProvider, so
                // this direct edge adds no platform floor.
                .product(name: "AriaMCP", package: "AriaMcpKit"),
                .product(name: "ServingLib", package: "ServingLib"),
                "MootDaemonProvider",
            ],
            path: "Sources/MootInstallerCore"
        ),
        // mootai's program: its arguments and the protocol-6 pipe loop over
        // ModelRuntimeKit's ModelHost and CorpusKitProviders' hosting loaders.
        // Every product process runs its models in one mootai child, so model
        // and KV-cache memory live in that process and leave when it exits.
        .target(
            name: "MootAIProgram",
            dependencies: [
                .product(name: "ArgumentParser", package: "swift-argument-parser"),
                .product(name: "FactExtractionKitProviders", package: "FactExtractionKit"),
                .product(name: "ModelRuntimeKit", package: "ModelRuntimeKit"),
                .product(name: "ModelRuntimeKitProviders", package: "ModelRuntimeKit"),
                .product(name: "CorpusKitProviders", package: "CorpusKit"),
                .product(name: "LatticeLibProviders", package: "LatticeLibProviders"),
                "MootFactExtractorActivation",
            ],
            path: "Sources/MootAIProgram"
        ),
        // The mootai executable: one file calling MootAIProgram.MootAICommand,
        // which links the kits' model factories (no model code here).
        .executableTarget(
            name: "mootai",
            dependencies: [
                "MootAIProgram",
                .product(name: "ArgumentParser", package: "swift-argument-parser"),
            ],
            path: "Sources/mootai"
        ),
        .target(
            name: "MootFactExtractorActivation",
            dependencies: [
                .product(name: "AriaMCP", package: "AriaMcpKit"),
                .product(name: "ContextDistillLib", package: "ContextDistillLib"),
                .product(name: "LatticeLib", package: "LatticeLib"),
                .product(name: "LatticeLibProviders", package: "LatticeLibProviders"),
                .product(name: "ModelRuntimeKitProviders", package: "ModelRuntimeKit"),
                .product(name: "ModelRuntimeKit", package: "ModelRuntimeKit"),
                .product(name: "CorpusKitProviders", package: "CorpusKit"),
                .product(name: "MootProductIdentity", package: "MootProductIdentity"),
                .product(name: "FactExtractionKit", package: "FactExtractionKit"),
                .product(name: "FactExtractionKitProviders", package: "FactExtractionKit"),
                .product(name: "GeniusLocusKit", package: "GeniusLocusKit"),
            ],
            path: "Sources/MootFactExtractorActivation"
        ),
        .executableTarget(
            name: "mootx01",
            dependencies: [
                .product(name: "ModelRuntimeKitProviders", package: "ModelRuntimeKit"),
                .product(name: "MootProductIdentity", package: "MootProductIdentity"),
                "MootEstateOpen",
                "MootInstallerCore",
                "MootDaemonProvider",
                "MootFactExtractorActivation",
                .product(name: "ArgumentParser", package: "swift-argument-parser"),
                // macOS-only: serve subcommand depends on the MCP stack + GLK.
                // On Linux these products are unavailable; ServeCommand.swift uses
                // #if os(macOS) guards so the Linux build omits the serve subcommand.
                .product(name: "AriaMCP", package: "AriaMcpKit"),
                // AriaResident: the shared resident-daemon runner (HTTP transport +
                // autonomic governor + telemetry/monitoring gate). `mootx01 serve` calls it
                // when resident (MOOTX01_HTTP_PORT/--http) so the product binary and
                // aria-mcp run identical resident wiring.
                .product(name: "AriaResident", package: "AriaMcpKit"),
                .product(name: "ServingLib", package: "ServingLib"),
                .product(name: "GeniusLocusKit", package: "GeniusLocusKit"),
                .product(name: "GeniusLocusKitSchemaMigrations", package: "GeniusLocusKit"),
                // CorpusKit + CorpusKitProviders: the dense-pooling convergence
                // step of `mootx01 upgrade` compares persisted basis frames with
                // the current codec format version.
                .product(name: "CorpusKit", package: "CorpusKit"),
                .product(name: "CorpusKitProviders", package: "CorpusKit"),
                .product(name: "LocusKit", package: "LocusKit"),
                .product(name: "LocusKitSchemaMigrations", package: "LocusKit"),
                // SynapseKit + SubstrateKernel: `mootx01 upgrade` span encode
                // and vector reclaim (see the package comment above).
                .product(name: "SynapseKit", package: "SynapseKit"),
                "SubstrateKernel",
                // SubstrateTypes: EpochMillis.from (see the package comment above).
                "SubstrateTypes",
                // VaultKit: DrawerMapping resolver for the kg_facts identity
                // backfill run by `mootx01 upgrade`.
                .product(name: "VaultKit", package: "VaultKit"),
                .product(name: "ObserverSinkSchemaMigrations", package: "ObserverSink"),
                .product(name: "PersistenceKit", package: "PersistenceKit"),
                .product(name: "PersistenceKitSchemaMigrations", package: "PersistenceKit"),
                .product(name: "PersistenceKitSQLite", package: "PersistenceKit"),
                // PersistenceKitPostgreSQL: `mootx01 upgrade` runs the audit
                // layout ladder and the estate-ID schema archive on a PostgreSQL
                // estate before any step opens it.
                .product(name: "PersistenceKitPostgreSQL", package: "PersistenceKit"),
                // ServeCommand's --in-memory path constructs InMemoryStorage
                // directly (accuracy-measurement posture, no filesystem in
                // the measurement path). Declared directly, not transitively.
                .product(name: "PersistenceKitInMemory", package: "PersistenceKit"),
                // ModelRuntimeKit: `mootx01 preference` reads and writes the
                // runtime memory preference (RuntimeMemoryPreference).
                .product(name: "ModelRuntimeKit", package: "ModelRuntimeKit"),
                // DreamCommand: NeuronKit provides DreamingDaemon + seam adapters;
                // QueueKit provides DrainLease for per-stream stampede prevention.
                .product(name: "NeuronKit", package: "NeuronKit"),
                .product(name: "QueueKit", package: "QueueKit"),
            ],
            path: "Sources/mootx01",
            swiftSettings: [.define("GLK_MIGRATION_FLAT_LAYOUT_TO_CATALOG")]
        ),
        .target(
            name: "MootDaemonProvider",
            dependencies: [
                .product(name: "GeniusLocusKit", package: "GeniusLocusKit"),
                .product(name: "MootProductIdentity", package: "MootProductIdentity"),
                .product(name: "AriaMCP", package: "AriaMcpKit"),
                .product(name: "ServingLib", package: "ServingLib"),
                "SubstrateKernel",
            ],
            path: "Sources/MootDaemonProvider"
        ),
        // The thin daemon shell. Deliberately name-adjacent to the LaunchAgent
        // service label com.mootx01.daemon (MootInstallerCore Paths/LaunchAgent)
        // so the installer can bind this binary behind that label without a
        // rename. The target contains one thin main.swift; the Xcode helper
        // target compiles the same directory.
        .executableTarget(
            name: "mootx01-daemon",
            dependencies: [
                "MootDaemonProvider",
                "MootCommunityDaemon",
            ],
            path: "Sources/mootx01-daemon"
        ),
        .executableTarget(
            name: "mootx01-daemon-contract-host",
            dependencies: [
                .product(name: "MootProductIdentity", package: "MootProductIdentity"),
                "MootDaemonProvider",
                "MootCommunityDaemon",
                .product(name: "AriaMCP", package: "AriaMcpKit"),
                .product(name: "ServingLib", package: "ServingLib"),
                .product(name: "LocusKit", package: "LocusKit"),
                .product(name: "PersistenceKit", package: "PersistenceKit"),
                .product(name: "PersistenceKitSQLite", package: "PersistenceKit"),
                .product(name: "GeniusLocusKit", package: "GeniusLocusKit"),
            ],
            path: "Sources/mootx01-daemon-contract-host"
        ),
        // Community 1.1 daemon composition. This is the shared CE core: estate
        // lifecycle, capture, reviews, Obsidian, transfer, and LAN contracts.
        // EstateEncryption supplies the post-keying cipher check for
        // CommunitySourceEstateAccess.
        .target(
            name: "MootCommunityDaemon",
            dependencies: [
                .product(name: "AriaResident", package: "AriaMcpKit"),
                "MootFactExtractorActivation",
                .product(name: "MootProductIdentity", package: "MootProductIdentity"),
                "MootDaemonProvider",
                "MootEstateOpen",
                .product(name: "LocusKit", package: "LocusKit"),
                .product(name: "PersistenceKit", package: "PersistenceKit"),
                .product(name: "PersistenceKitSQLite", package: "PersistenceKit"),
                .product(name: "EstateEncryption", package: "EstateEncryption"),
                .product(name: "SQLCipher", package: "SQLCipher"),
                .product(name: "AriaMCP", package: "AriaMcpKit"),
                .product(name: "ServingLib", package: "ServingLib"),
                .product(name: "VaultKit", package: "VaultKit"),
                .product(name: "GeniusLocusKit", package: "GeniusLocusKit"),
                // The estate host runs the migration catalog's prepare step and
                // the manifest refresh after every open, as serve does.
                .product(name: "GeniusLocusKitSchemaMigrations", package: "GeniusLocusKit"),
                // CommunityLANCoordinator uses POSIXSocket, HTTPRequest and HTTPResponse for LAN
                // transport. LoopbackHTTP is declared at package level above.
                .product(name: "LoopbackHTTP", package: "LoopbackHTTP"),
            ],
            path: "Sources/MootCommunityDaemon"
        ),
        // NOTE: MootDaemonFederation, MootProductDock, and their tests are NOT
        // listed here. They are EE-only targets and must never be declared in
        // this CE manifest. See Package.swift for the full EE target set.
        .testTarget(
            name: "MootFactExtractorActivationTests",
            dependencies: [
                "MootFactExtractorActivation",
                // mootx01's serve and dream entry builders, which
                // MootAIChildEntryInstallTests drives through @testable import.
                "mootx01",
                // mootai's argument parsing (`--prefill-tokens`), its pipe loop
                // and its bench process.
                "MootAIProgram",
                // The mootai child fixtures and the finder and Arctic package
                // fixtures shared with MootFactExtractorActivationIntegrationTests.
                "Mootx01TestSupport",
                .product(name: "ModelRuntimeKit", package: "ModelRuntimeKit"),
                .product(name: "ModelRuntimeKitProviders", package: "ModelRuntimeKit"),
                .product(name: "MootProductIdentity", package: "MootProductIdentity"),
                .product(name: "FactExtractionKit", package: "FactExtractionKit"),
                .product(name: "FactExtractionKitProviders", package: "FactExtractionKit"),
                .product(name: "GeniusLocusKit", package: "GeniusLocusKit"),
                .product(name: "GeniusLocusKitSchemaMigrations", package: "GeniusLocusKit"),
                // LocusKit and PersistenceKit*: MootAIChildEntryInstallTests
                // creates the in-memory and SQLite estates its serve and dream
                // entries run on; FactExtractorBuilderTests an in-memory one.
                .product(name: "LocusKit", package: "LocusKit"),
                .product(name: "PersistenceKit", package: "PersistenceKit"),
                .product(name: "PersistenceKitInMemory", package: "PersistenceKit"),
                .product(name: "PersistenceKitSQLite", package: "PersistenceKit"),
            ],
            path: "Tests/MootFactExtractorActivationTests"
        ),
        .testTarget(
            name: "MootDaemonProviderTests",
            dependencies: [
                "MootDaemonProvider",
                .product(name: "GeniusLocusKit", package: "GeniusLocusKit"),
                .product(name: "AriaMCP", package: "AriaMcpKit"),
                .product(name: "ServingLib", package: "ServingLib"),
                "SubstrateKernel",
            ],
            path: "Tests/MootDaemonProviderTests"
        ),
        .testTarget(
            name: "MootDaemonProviderIntegrationTests",
            dependencies: [
                "MootDaemonProvider",
                .product(name: "GeniusLocusKit", package: "GeniusLocusKit"),
            ],
            path: "Tests/Integration/MootDaemonProviderIntegrationTests"
        ),
        .testTarget(
            name: "MootCommunityDaemonTests",
            dependencies: [
                "MootFactExtractorActivation",
                .product(name: "AriaResident", package: "AriaMcpKit"),
                "MootCommunityDaemon",
                "MootDaemonProvider",
                // The review scratch, estate seeding and session readers shared
                // with MootCommunityDaemonIntegrationTests.
                "Mootx01TestSupport",
                .product(name: "LocusKit", package: "LocusKit"),
                .product(name: "PersistenceKit", package: "PersistenceKit"),
                .product(name: "PersistenceKitSQLite", package: "PersistenceKit"),
                .product(name: "LocusKitEstateFixture", package: "LocusKit"),
                // EstateEncryption: K-333 cipher-check tests drive its cipherStatusOverride seam (@testable) and build a keyed estate.
                .product(name: "EstateEncryption", package: "EstateEncryption"),
                .product(name: "AriaMCP", package: "AriaMcpKit"),
                .product(name: "ServingLib", package: "ServingLib"),
                .product(name: "GeniusLocusKit", package: "GeniusLocusKit"),
                .product(name: "GeniusLocusKitSchemaMigrations", package: "GeniusLocusKit"),
                .product(name: "VaultKit", package: "VaultKit"),
                .product(name: "PersistenceKitInMemory", package: "PersistenceKit"),
            ],
            path: "Tests/MootCommunityDaemonTests",
            exclude: ["PHYSICAL_ACCEPTANCE.md"]
        ),
        // Community bookmark decode against real temp directories and real
        // bookmark resolution, the hosted-estates listings against a real
        // estate and the real prebound resident, the review session under a
        // caller's unlock against a real SQLite estate and estate host, the
        // contract review-additions suite, which reads contract.json from disk,
        // and the transfer endpoint suite against real temp directories, an
        // in-memory estate and the real transfer coordinator, and the census
        // source access's read-only open refusal against a real fixture estate:
        // integration by path (Tests/Integration/), so the unit run skips it.
        .testTarget(
            name: "MootCommunityDaemonIntegrationTests",
            dependencies: [
                "MootCommunityDaemon",
                "MootDaemonProvider",
                "Mootx01TestSupport",
                .product(name: "AriaResident", package: "AriaMcpKit"),
                .product(name: "AriaMCP", package: "AriaMcpKit"),
                .product(name: "ServingLib", package: "ServingLib"),
                .product(name: "LocusKit", package: "LocusKit"),
                .product(name: "GeniusLocusKit", package: "GeniusLocusKit"),
                .product(name: "PersistenceKit", package: "PersistenceKit"),
                .product(name: "PersistenceKitInMemory", package: "PersistenceKit"),
                .product(name: "VaultKit", package: "VaultKit"),
                .product(name: "LocusKitEstateFixture", package: "LocusKit"),
                .product(name: "GeniusLocusKitSchemaMigrations", package: "GeniusLocusKit"),
                .product(name: "PersistenceKitSQLite", package: "PersistenceKit"),
                // EstateEncryption: the read-only open refusal test drives its sqliteInitializeOverride seam (@testable).
                .product(name: "EstateEncryption", package: "EstateEncryption"),
            ],
            path: "Tests/Integration/MootCommunityDaemonIntegrationTests"
        ),
        .testTarget(
            name: "MootFactExtractorActivationIntegrationTests",
            dependencies: [
                "MootFactExtractorActivation",
                "mootx01",
                "mootai",
                "MootAIProgram",
                "Mootx01TestSupport",
                .product(name: "AriaMCP", package: "AriaMcpKit"),
                .product(name: "FactExtractionKit", package: "FactExtractionKit"),
                .product(name: "FactExtractionKitProviders", package: "FactExtractionKit"),
                .product(name: "CorpusKitProviders", package: "CorpusKit"),
                .product(name: "ModelRuntimeKit", package: "ModelRuntimeKit"),
                .product(name: "ModelRuntimeKitProviders", package: "ModelRuntimeKit"),
                .product(name: "MootProductIdentity", package: "MootProductIdentity"),
                .product(name: "GeniusLocusKit", package: "GeniusLocusKit"),
                .product(name: "GeniusLocusKitSchemaMigrations", package: "GeniusLocusKit"),
                .product(name: "LocusKit", package: "LocusKit"),
                .product(name: "PersistenceKit", package: "PersistenceKit"),
                .product(name: "PersistenceKitSQLite", package: "PersistenceKit"),
                .product(name: "QueueKit", package: "QueueKit"),
                "SubstrateTypes",
            ],
            path: "Tests/Integration/MootFactExtractorActivationIntegrationTests",
            // Fixtures holds the canonical cl100k ranks file BuilderSlotSeamTests reads through #filePath; not a resource.
            exclude: ["Fixtures"]
        ),
        // Shared installer integration proofs use real child processes and files.
        // Package.swift declares the same installer-only target.
        .testTarget(
            name: "MootInstallerCoreIntegrationTests",
            dependencies: ["MootInstallerCore", "Mootx01TestSupport"],
            path: "Tests/Integration/MootInstallerCoreIntegrationTests"
        ),
        .testTarget(
            name: "MootInstallerCoreTests",
            dependencies: [
                "MootEstateOpen",
                "MootInstallerCore",
                "Mootx01TestSupport",
                // The twenty-row plaintext estate fixture. Test
                // support only: detection has to be proven against a REAL estate
                // file, and the production estate is never an acceptable target.
                .product(name: "LocusKitEstateFixture", package: "LocusKit"),
                // AriaMCP: the safety-net test compares the pinned inventory
                // against the live ToolProjection under every opt-in flag
                // combination to catch future drift before it ships as `ask`.
                .product(name: "AriaMCP", package: "AriaMcpKit"),
                .product(name: "ServingLib", package: "ServingLib"),
                // PersistenceKit: ServeResidencyTests builds a private
                // ResidentMemoryLedger and compares ResidencyHint / ResidentIndexBudget.
                .product(name: "PersistenceKit", package: "PersistenceKit"),
                // PersistenceKitSQLite: UpgradeReclaimSetTests opens real SQLite estates (SQLiteStorage).
                .product(name: "PersistenceKitSQLite", package: "PersistenceKit"),
                // SynapseKit: UpgradeReclaimSetTests drives the vector reclaim
                // through VectorStore and its schema declaration. The SynapseKit
                // package is already a dependency of this package; this edge
                // adds no platform floor.
                .product(name: "SynapseKit", package: "SynapseKit"),
            ],
            path: "Tests/MootInstallerCoreTests"
        ),
        .target(
            name: "Mootx01TestSupport",
            dependencies: [
                "MootCommunityDaemon",
                "MootFactExtractorActivation",
                // launchctlAbsent's type, LaunchAgent.LaunchctlExecutor.
                "MootInstallerCore",
                .product(name: "AriaMCP", package: "AriaMcpKit"),
                .product(name: "ServingLib", package: "ServingLib"),
                "SubstrateKernel",
                .product(name: "CorpusKitProviders", package: "CorpusKit"),
                .product(name: "FactExtractionKit", package: "FactExtractionKit"),
                .product(name: "FactExtractionKitProviders", package: "FactExtractionKit"),
                .product(name: "GeniusLocusKit", package: "GeniusLocusKit"),
                .product(name: "GeniusLocusKitSchemaMigrations", package: "GeniusLocusKit"),
                .product(name: "LocusKit", package: "LocusKit"),
                .product(name: "ModelRuntimeKit", package: "ModelRuntimeKit"),
                .product(name: "MootProductIdentity", package: "MootProductIdentity"),
                .product(name: "PersistenceKit", package: "PersistenceKit"),
                .product(name: "PersistenceKitInMemory", package: "PersistenceKit"),
                .product(name: "PersistenceKitSQLite", package: "PersistenceKit"),
            ],
            path: "Tests/Mootx01TestSupport"
        ),
        .testTarget(
            name: "Mootx01CLITests",
            dependencies: [
                "mootx01",
                "Mootx01TestSupport",
                // PersistenceKitPostgreSQL: the PostgreSQL estate fixtures in
                // UpgradePostgreSQLEstateTests open the estate the upgrade
                // converted. PersistenceKitPostgreSQLTestSupport: the
                // `.freshPostgreSQLDatabase` trait and the admin helpers the
                // legacy-table seed statements run through.
                .product(name: "PersistenceKitPostgreSQL", package: "PersistenceKit"),
                .product(name: "PersistenceKitSchemaMigrations", package: "PersistenceKit"),
                .product(name: "PersistenceKitPostgreSQLTestSupport", package: "PersistenceKit"),
                .product(name: "LocusKitSchemaMigrations", package: "LocusKit"),
                .product(name: "GeniusLocusKitSchemaMigrations", package: "GeniusLocusKit"),
            ],
            path: "Tests/Mootx01CLITests"
        ),
        // The upgrade's matrix-records step against a real temporary SQLite
        // estate, the MultiEstateMount suites (real estates, a stand-in resident
        // process, in-process serves), the serve format-stamp check, the
        // pre-encryption orphan refusals and the models install suite (real
        // tarballs, tar processes, temporary settings folders): integration by
        // path (Tests/Integration/).
        .testTarget(
            name: "Mootx01CLIIntegrationTests",
            dependencies: [
                "mootx01",
                "MootDaemonProvider",
                "MootCommunityDaemon",
                "mootx01-daemon-contract-host",
                .product(name: "AriaMCP", package: "AriaMcpKit"),
                .product(name: "ServingLib", package: "ServingLib"),
                "SubstrateKernel",
                "Mootx01TestSupport",
                "MootEstateOpen",
                "MootInstallerCore",
                .product(name: "ArgumentParser", package: "swift-argument-parser"),
                .product(name: "GeniusLocusKit", package: "GeniusLocusKit"),
                .product(name: "GeniusLocusKitSchemaMigrations", package: "GeniusLocusKit"),
                .product(name: "LocusKit", package: "LocusKit"),
                .product(name: "PersistenceKit", package: "PersistenceKit"),
                .product(name: "PersistenceKitSQLite", package: "PersistenceKit"),
                .product(name: "VaultKit", package: "VaultKit"),
                .product(name: "PersistenceKitSchemaMigrations", package: "PersistenceKit"),
            ],
            path: "Tests/Integration/Mootx01CLIIntegrationTests"
        ),
        // Single-source harness, digest and fixture-loading support for the
        // retained families, static integration checks and review validation.
        .target(
            name: "MootCommunityContractSupport",
            dependencies: [
                "MootDaemonProvider",
                "Mootx01TestSupport",
                .product(name: "AriaMCP", package: "AriaMcpKit"),
                .product(name: "ServingLib", package: "ServingLib"),
                "SubstrateKernel",
            ],
            path: "Tests/MootCommunityContractSupport"
        ),
        .testTarget(
            name: "MootCommunityContractTests",
            dependencies: [
                "MootDaemonProvider",
                "Mootx01TestSupport",
                "MootCommunityContractSupport",
                "mootx01-daemon-contract-host",
                .product(name: "AriaMCP", package: "AriaMcpKit"),
            ],
            path: "Tests/MootCommunityContractTests"
        ),
        .testTarget(
            name: "MootCommunityContractIntegrationTests",
            dependencies: [
                "MootCommunityContractSupport",
                "Mootx01TestSupport",
                "MootDaemonProvider",
                .product(name: "AriaMCP", package: "AriaMcpKit"),
            ],
            path: "Tests/Integration/MootCommunityContractIntegrationTests"
        ),
        .testTarget(
            name: "MootCommunityContractValidationTests",
            dependencies: [
                "MootCommunityContractSupport",
                "Mootx01TestSupport",
                "MootDaemonProvider",
                "mootx01-daemon-contract-host",
                .product(name: "AriaMCP", package: "AriaMcpKit"),
            ],
            path: "Tests/Validation/MootCommunityContractValidationTests"
        ),
    ]
)
