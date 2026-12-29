// swift-tools-version:6.2
//
// AriaMcpKit: the MCP boundary of MOOTx01 (stdio + loopback HTTP transports).
//
// Exposes a GeniusLocusKit estate to any MCP client over local stdio or a
// resident loopback HTTP (Streamable-HTTP) transport. The wire is hand-rolled
// JSON-RPC 2.0 (no MCP SDK dependency): a tool registry, a request dispatcher
// over initialize, ping, notifications, tools/list, and tools/call, and a
// read-write loop. Over stdio, stdout carries only JSON-RPC; all logging goes
// to stderr (docs/reference/ARIA_MCP_SPEC.md §6.1). The HTTP transport
// (HTTPServer.swift) consumes the shared LoopbackHTTP lib and drives the same
// dispatcher.
//
// The projected tool surface is the v2 selected catalog
// (Sources/AriaMCP/AriaV2SelectedCatalog.swift); its projection onto MCP is
// docs/reference/ARIA_MCP_SPEC.md §3.3.
//
// Library + executable split: AriaMCP is the library so the test target can
// import and exercise the JSON-RPC dispatcher, the transports, and the
// estate-routing layer without spawning a process. This package declares no
// executable target: the aria-mcp executable lives in apps/aria-mcp-server and
// links the library products below.

import PackageDescription
import Foundation

let group = ProcessInfo.processInfo.environment["GROUP"]

var targets: [Target] = [
        .target(
            name: "AriaMCPWire",
            dependencies: [
                .product(name: "MootProductIdentity", package: "MootProductIdentity"),
                .product(name: "ServingLib", package: "ServingLib"),
            ],
            path: "Sources/AriaMCPWire"
        ),
        .target(
            name: "AriaMCP",
            dependencies: [
                .product(name: "MootProductIdentity", package: "MootProductIdentity"),
                "AriaMCPWire",
                .product(name: "GeniusLocusKit", package: "GeniusLocusKit"),
                .product(name: "GeniusLocusKitSchemaMigrations", package: "GeniusLocusKit"),
                .product(name: "NeuronKit", package: "NeuronKit"),
                .product(name: "CognitionKit", package: "CognitionKit"),
                .product(name: "FactExtractionKit", package: "FactExtractionKit"),
                .product(name: "LocusKit", package: "LocusKit"),
                .product(name: "PersistenceKit", package: "PersistenceKit"),
                .product(name: "PersistenceKitInMemory", package: "PersistenceKit"),
                .product(name: "SubstrateML", package: "SubstrateML"),
                .product(name: "SubstrateTypes", package: "SubstrateTypes"),
                .product(name: "VaultKit", package: "VaultKit"),
                // LatticeLib backs the governor's PoolReducer.reduce trigger
                // (AutonomicGovernor.swift): the low-cadence novel-token merge-back.
                .product(name: "LatticeLib", package: "LatticeLib"),
                // ModelRuntimeKit: ModelPlacements, the fact_models placements moot_estate_status reports.
                .product(name: "ModelRuntimeKit", package: "ModelRuntimeKit"),
                // EideticLib backs moot_reclassify_fdc, the estate FDC repair tool.
                .product(name: "EideticLib", package: "EideticLib"),
                // LoopbackHTTP backs HTTPServer.swift (the resident HTTP MCP transport).
                .product(name: "LoopbackHTTP", package: "LoopbackHTTP"),
                // ContextDistillLib: inline distillation at read time for depth:distilled
                // and moot_recall_distilled.
                .product(name: "ContextDistillLib", package: "ContextDistillLib"),
                .product(name: "ServingLib", package: "ServingLib"),
            ],
            path: "Sources/AriaMCP",
            // Privacy manifest: deriveBuildSerial reads the running
            // executable's mtime (FileTimestamp C617.1); the manifest rides
            // the resource bundle so Xcode's privacy report aggregates it.
            resources: [.copy("PrivacyInfo.xcprivacy")]
        ),
        .target(
            name: "AriaResident",
            dependencies: [
                .product(name: "MootProductIdentity", package: "MootProductIdentity"),
                "AriaMCP",
                // LatticeLib: the governor pool locations that EstateHost and
                // ResidentConfig default to are NovelPoolSubmitter's platform
                // paths, which live in LatticeLib.
                .product(name: "LatticeLib", package: "LatticeLib"),
                .product(name: "GeniusLocusKit", package: "GeniusLocusKit"),
                // NeuronKit: AriaResident constructs NeuronKit.AutonomicGovernor.
                // App→kit layering (downstream→upstream), no inversion. The AriaMCP
                // target also lists NeuronKit for its own direct uses (recall, lens
                // tools, etc.); this dep is the AriaResident target's own declaration.
                // SynapseKit: AriaResident owns EstateHNSWGraphMaintenance, the production
                // adapter behind NeuronKit's pure HNSWGraphMaintenance seam. The adapter
                // holds a live VectorStore handle and calls three write methods, so it
                // must sit at the app layer: NeuronKit may not hold storage (B-1). The
                // seam protocol stays in NeuronKit and carries no SynapseKit type.
                .product(name: "SynapseKit", package: "SynapseKit"),
                .product(name: "NeuronKit", package: "NeuronKit"),
                // CognitionKit: AriaResident injects the graphAnalyticsHandler closure
                // (Keystones + ConstellationLens) into NeuronKit.AutonomicGovernor.
                // The closure is the injection seam that keeps NeuronKit free of
                // CognitionKit (CognitionKit depends on NeuronKit, not the reverse).
                // CognitionKit is a host concern — used here, not in the AriaMCP
                // library core. App→kit layering, no inversion.
                .product(name: "CognitionKit", package: "CognitionKit"),
                // Telemetry lives HERE (the composition layer), not in AriaMCP —
                // keeping the JSON-RPC core free of ObserverSink/IntellectusLib.
                .product(name: "ObserverSink", package: "ObserverSink"),
                .product(name: "IntellectusLib", package: "IntellectusLib"),
                // VaultKit: VaultResidentService, the continuous vault↔estate sync,
                // is started and stopped by AriaResident alongside the daemon lifecycle.
                .product(name: "VaultKit", package: "VaultKit"),
                // FactExtractionKit: ResidentConfig carries a (any FactExtractor)?
                // and runResidentDaemon activates it at estate open when the estate's
                // fact_extraction setting is on. App → kit layering, no inversion.
                .product(name: "FactExtractionKit", package: "FactExtractionKit"),
                .product(name: "PersistenceKit", package: "PersistenceKit"),
            ],
            path: "Sources/AriaResident"
        ),
        // Fixtures and helpers shared by AriaMCPTests and AriaMCPIntegrationTests (contradiction-propose estate, first-party signed requests, scalar-quoting vector, vault-tool and Autonomic Governor harness, dataset stored-row reader); not a product.
        .target(
            name: "AriaMCPTestSupport",
            dependencies: [
                "AriaMCP",
                "AriaMCPWire",
                .product(name: "GeniusLocusKit", package: "GeniusLocusKit"),
                .product(name: "LocusKit", package: "LocusKit"),
                .product(name: "PersistenceKit", package: "PersistenceKit"),
                .product(name: "PersistenceKitInMemory", package: "PersistenceKit"),
                .product(name: "SubstrateTypes", package: "SubstrateTypes"),
                .product(name: "SynapseKit", package: "SynapseKit"),
                .product(name: "ServingLib", package: "ServingLib"),
                .product(name: "LoopbackHTTP", package: "LoopbackHTTP"),
            ],
            path: "Tests/AriaMCPTestSupport"
        ),
        .testTarget(
            name: "AriaMCPTests",
            dependencies: [
                "AriaMCP",
                "AriaMCPTestSupport",
                .product(name: "MootProductIdentity", package: "MootProductIdentity"),
                .product(name: "GeniusLocusKit", package: "GeniusLocusKit"),
                .product(name: "GeniusLocusKitSchemaMigrations", package: "GeniusLocusKit"),
                .product(name: "NeuronKit", package: "NeuronKit"),
                .product(name: "CognitionKit", package: "CognitionKit"),
                .product(name: "LocusKit", package: "LocusKit"),
                .product(name: "PersistenceKit", package: "PersistenceKit"),
                .product(name: "PersistenceKitInMemory", package: "PersistenceKit"),
                // SQLite backend: needed for the persistence round-trip tests.
                .product(name: "PersistenceKitSQLite", package: "PersistenceKit"),
                // PostgreSQL backend: needed for the precedence-ladder config tests.
                .product(name: "PersistenceKitPostgreSQL", package: "PersistenceKit"),
                // CorpusKit + SynapseKit: DurableSemanticRecallTests and other tests here
                // import them; the tests wire the estate through kit.wireGLKSubstores, as
                // AriaMCPMain does, and assert the BM25/vector lanes light up and survive
                // a restart.
                .product(name: "CorpusKit", package: "CorpusKit"),
                // The native RI provider is exercised through the public ARIA
                // service and GLK authority in an in-memory estate.
                .product(name: "CorpusKitProviders", package: "CorpusKit"),
                .product(name: "SynapseKit", package: "SynapseKit"),
                .product(name: "VaultKit", package: "VaultKit"),
                // LoopbackHTTP: AriaSurfaceV2Tests and HTTPServerManagerLaneSurfacesTests import it.
                .product(name: "LoopbackHTTP", package: "LoopbackHTTP"),
                // ConvergenceKit + ConvergenceKitNone: EstateStatusSyncTests exercises
                // the sync vocabulary using NoSyncEngine (disabled / enabled)
                // to assert the canonical vocabulary is reported correctly.
                .product(name: "ConvergenceKit", package: "ConvergenceKit"),
                .product(name: "ConvergenceKitNone", package: "ConvergenceKit"),
                // SubstrateTypes: FactTimelineLifecycleTagTests assert the
                // fact_timeline lifecycle tag against the canonical
                // RowState.cluster classifier (the substrate primitive the
                // runner derives the active/retired partition from).
                .product(name: "SubstrateTypes", package: "SubstrateTypes"),
                // QueueKit: DreamRunnerTests import DrainLease to test the stampede-
                // prevention predicate (second dreamer must stand down while
                // first holds a fresh lease).
                .product(name: "QueueKit", package: "QueueKit"),
                // ModelRuntimeKit: AriaV2EstateDiagnosticsTests builds a ModelPlacement.
                .product(name: "ModelRuntimeKit", package: "ModelRuntimeKit"),
                .product(name: "ServingLib", package: "ServingLib"),
                .product(name: "SubstrateKernel", package: "SubstrateKernel"),
            ],
            path: "Tests/AriaMCPTests"
        ),
        // EstateHost harness (estate open and host config) shared by AriaResidentTests, AriaResidentIntegrationTests and AriaResidentValidationTests; not a product.
        .target(
            name: "AriaResidentTestSupport",
            dependencies: [
                "AriaResident",
                .product(name: "GeniusLocusKit", package: "GeniusLocusKit"),
                .product(name: "LocusKit", package: "LocusKit"),
                .product(name: "PersistenceKit", package: "PersistenceKit"),
                .product(name: "PersistenceKitInMemory", package: "PersistenceKit"),
            ],
            path: "Tests/AriaResidentTestSupport"
        ),
        .testTarget(
            name: "AriaResidentTests",
            dependencies: [
                "AriaResident",
                "AriaResidentTestSupport",
                .product(name: "ObserverSink", package: "ObserverSink"),
                .product(name: "IntellectusLib", package: "IntellectusLib"),
                // FactExtractionKitProviders: testExtractor.swift's ClosureFactExtractor (used by
                // FactExtractionDutyWorkerTests and FactExtractionOnEdgeActivationTests)
                // stands in for a real model; FactExtractionLiveProofTests imports it.
                .product(name: "FactExtractionKitProviders", package: "FactExtractionKit"),
                // GeniusLocusKit + LocusKit + InMemory: FactExtractionDutyWorkerTests,
                // FactExtractionOnEdgeActivationTests and FactExtractionLiveProofTests spin up in-memory estates.
                // LocusKit provides OwnerCredentials; PersistenceKit provides
                // EstateConfiguration; PersistenceKitInMemory provides InMemoryStorage.
                .product(name: "GeniusLocusKit", package: "GeniusLocusKit"),
                .product(name: "GeniusLocusKitSchemaMigrations", package: "GeniusLocusKit"),
                .product(name: "LocusKit", package: "LocusKit"),
                .product(name: "PersistenceKit", package: "PersistenceKit"),
                .product(name: "PersistenceKitSQLite", package: "PersistenceKit"),
                .product(name: "PersistenceKitInMemory", package: "PersistenceKit"),
                // ModelRuntimeKit: FactExtractionLiveProofTests starts the extractor's MootAIChild.
                .product(name: "ModelRuntimeKit", package: "ModelRuntimeKit"),
                .product(name: "ServingLib", package: "ServingLib"),
            ],
            path: "Tests/AriaResidentTests"
        ),
]
// Tests/Integration/ selects the integration group (scripts/moot-test, S-456).
// Real clocks, loopback sockets, SQLite files and seed-file imports stay
// out of unit runs.
// moot-test exports GROUP for group runs and unsets it for unit, so a unit run never declares or compiles this target.
if group == "integration" {
    targets.append(.testTarget(
        name: "AriaMCPIntegrationTests",
        dependencies: [
            "AriaMCP",
            "AriaMCPWire",
            "AriaMCPTestSupport",
            // MootProductIdentity: the first-party fixtures name the descriptor's
            // provider and service, and the loopback tests import it.
            .product(name: "MootProductIdentity", package: "MootProductIdentity"),
            .product(name: "GeniusLocusKit", package: "GeniusLocusKit"),
            // Rendered-span twins provision the current layout and join real
            // Synapse span rows to Cognition recall and the ARIA authority.
            .product(name: "GeniusLocusKitSchemaMigrations", package: "GeniusLocusKit"),
            // CorpusKit: AriaV2DrainStatusLaneTests imports it.
            .product(name: "CorpusKit", package: "CorpusKit"),
            .product(name: "SynapseKit", package: "SynapseKit"),
            .product(name: "CognitionKit", package: "CognitionKit"),
            .product(name: "ContextDistillLib", package: "ContextDistillLib"),
            .product(name: "LocusKit", package: "LocusKit"),
            // NeuronKit: AriaV2DreamReceiptTests build NeuronKit DreamTunnelPairs;
            // AutonomicGovernorIntegrationTests construct AutonomicGovernor.
            .product(name: "NeuronKit", package: "NeuronKit"),
            .product(name: "PersistenceKit", package: "PersistenceKit"),
            .product(name: "PersistenceKitInMemory", package: "PersistenceKit"),
            // SQLite backend: the first-party lane tests reopen a SQLite estate.
            .product(name: "PersistenceKitSQLite", package: "PersistenceKit"),
            .product(name: "LoopbackHTTP", package: "LoopbackHTTP"),
            // SubstrateTypes: contradiction batch fixtures construct Fingerprint256 values.
            .product(name: "SubstrateTypes", package: "SubstrateTypes"),
            // VaultKit: VaultToolsDiskIntegrationTests names VaultKitError and VaultExportManifest;
            // VaultToolsJobIntegrationTests imports it.
            .product(name: "VaultKit", package: "VaultKit"),
            .product(name: "ServingLib", package: "ServingLib"),
            .product(name: "SubstrateKernel", package: "SubstrateKernel"),
        ],
        path: "Tests/Integration/AriaMCPIntegrationTests"
    ))
    // AriaResidentIntegrationTests: the resident tests that open real estates or drive the
    // process-wide Intellectus gate.
    targets.append(.testTarget(
        name: "AriaResidentIntegrationTests",
        dependencies: [
            "AriaResident",
            "AriaResidentTestSupport",
            // AriaMCP: DispatchNowPinTests, ShapedRecallCallerNowTests, EstateHostTests,
            // ServerMetricsTelemetryIntegrationTests and FactExtractionWithoutPackageTests import it;
            // AriaMCPWire: DispatchNowPinTests and ShapedRecallCallerNowTests.
            "AriaMCP",
            "AriaMCPWire",
            .product(name: "ObserverSink", package: "ObserverSink"),
            .product(name: "IntellectusLib", package: "IntellectusLib"),
            .product(name: "GeniusLocusKit", package: "GeniusLocusKit"),
            .product(name: "GeniusLocusKitSchemaMigrations", package: "GeniusLocusKit"),
            .product(name: "LocusKit", package: "LocusKit"),
            .product(name: "PersistenceKit", package: "PersistenceKit"),
            // PersistenceKitSQLite: StatsStoreReadFailureIntegrationTests drops a
            // table through a raw SQLite connection.
            .product(name: "PersistenceKitSQLite", package: "PersistenceKit"),
            .product(name: "PersistenceKitInMemory", package: "PersistenceKit"),
            // CognitionKit: EstateHostTests derive each wing's expected
            // Keystones and Constellation shape from the same recipes the host runs.
            .product(name: "CognitionKit", package: "CognitionKit"),
            // FactExtractionKit: FactExtractionWithoutPackageTests' EarlierExtractor conforms to FactExtractor.
            .product(name: "FactExtractionKit", package: "FactExtractionKit"),
            // FactExtractionKitProviders: FactExtractionActivationTests' ClosureFactExtractor.
            .product(name: "FactExtractionKitProviders", package: "FactExtractionKit"),
            .product(name: "ServingLib", package: "ServingLib"),
        ],
        path: "Tests/Integration/AriaResidentIntegrationTests"
    ))
    // Its own target: its one test installs the process-wide liveness reporter on
    // globalConcurrencyGate, so no other test shares that state.
    targets.append(.testTarget(
        name: "AriaMCPGateLivenessWiringTests",
        dependencies: ["AriaMCP", .product(name: "ServingLib", package: "ServingLib")],
        path: "Tests/Integration/AriaMCPGateLivenessWiringTests"
    ))
}
// Tests/Validation/ selects the validation group (scripts/moot-test, S-456).
// A validation test compares a measurement with a target.
// moot-test exports GROUP for group runs and unsets it for unit, so a unit run never declares or compiles this target.
if group == "validation" {
    targets.append(.testTarget(
        name: "AriaMCPValidationTests",
        dependencies: [
            "AriaMCP",
            "AriaMCPWire",
            // MootProductIdentity: the raw-reader cancellation test checks the
            // dedicated read thread's name.
            .product(name: "MootProductIdentity", package: "MootProductIdentity"),
            .product(name: "GeniusLocusKit", package: "GeniusLocusKit"),
            .product(name: "LocusKit", package: "LocusKit"),
            .product(name: "PersistenceKit", package: "PersistenceKit"),
            .product(name: "PersistenceKitSQLite", package: "PersistenceKit"),
            .product(name: "VaultKit", package: "VaultKit"),
        ],
        path: "Tests/Validation/AriaMCPValidationTests"
    ))
    // AriaResidentValidationTests: EstateHost's stop latency measured against its bound.
    targets.append(.testTarget(
        name: "AriaResidentValidationTests",
        dependencies: [
            "AriaResident",
            "AriaResidentTestSupport",
            .product(name: "GeniusLocusKit", package: "GeniusLocusKit"),
        ],
        path: "Tests/Validation/AriaResidentValidationTests"
    ))
}

let package = Package(
    name: "AriaMcpKit",
    platforms: [
        .macOS("27.0"),
        .iOS("27.0"),
    ],
    products: [
        .library(name: "AriaMCPWire", targets: ["AriaMCPWire"]),
        .library(name: "AriaMCP", targets: ["AriaMCP"]),
        // AriaResident: the resident-daemon composition layer (telemetry, the
        // observer, the Autonomic Governor hookup, estate HNSW graph
        // maintenance), shared by both the product binary (mootx01 serve) and
        // aria-mcp so the resident wiring exists once. Sits ABOVE the
        // telemetry-free AriaMCP core.
        .library(name: "AriaResident", targets: ["AriaResident"]),
    ],
    traits: [],
    dependencies: [
        .package(name: "MootProductIdentity", path: "../../libs/MootProductIdentity"),
        .package(
            name: "GeniusLocusKit",
            path: "../GeniusLocusKit",
            traits: [
                "MigrationFloor1_0",
            ]
        ),
        .package(name: "NeuronKit", path: "../NeuronKit"),
        // SubstrateML provides the ARM (MiningThresholds) and FCA
        // (BoundedConceptMiner, FormalAttribute, FormalContext) types consumed
        // by AriaV2LensLower.swift.
        .package(name: "SubstrateML", path: "../../libs/SubstrateML"),
        .package(name: "CognitionKit", path: "../CognitionKit"),
        .package(name: "LocusKit", path: "../LocusKit"),
        // CorpusKit + SynapseKit: the AriaMCPTests target uses CorpusKit (and
        // CorpusKitProviders); SynapseKit is used by AriaResident
        // (EstateHNSWGraphMaintenance) and by the tests. The aria-mcp executable
        // does not construct a Corpus or VectorStore: it calls
        // GeniusLocusKit's kit.wireGLKSubstores. App → kit layering
        // (downstream→upstream), no inversion.
        .package(name: "CorpusKit", path: "../CorpusKit"),
        .package(name: "SynapseKit", path: "../SynapseKit"),
        // SubstrateTypes provides the shared substrate primitives (EpochMillis,
        // RowState) that the lens, tool and transport sources import. App → lib
        // layering, no inversion.
        .package(name: "SubstrateTypes", path: "../../libs/SubstrateTypes"),
        .package(name: "PersistenceKit", path: "../PersistenceKit"),
        // VaultKit: the moot_vault_* tool family consumes VaultBridge.
        // Layering is downstream→upstream (AriaMcpKit → VaultKit); no inversion.
        .package(name: "VaultKit", path: "../VaultKit"),
        // ObserverSink + IntellectusLib: the manager-telemetry pipeline.
        // AriaResident (not the AriaMCP library) installs a PersistenceStatsSink
        // against the manager's stats store and drives Intellectus.setEnabled
        // from the store flag, so the headless ARIA deployment self-reports when
        // the manager turns monitoring on. App → lib layering, no inversion.
        // The telemetry pipeline is specified in docs/reference/MOOT_MGR_SPEC.md.
        .package(name: "ObserverSink", path: "../../libs/ObserverSink"),
        .package(name: "IntellectusLib", path: "../../libs/IntellectusLib"),
        // LoopbackHTTP: the shared zero-dependency loopback HTTP/1.1 server that
        // backs the resident HTTP MCP transport (HTTPServer.swift). App→lib
        // (downstream→upstream), no inversion; LoopbackHTTP has zero deps.
        .package(name: "LoopbackHTTP", path: "../../libs/LoopbackHTTP"),
        .package(name: "ServingLib", path: "../../libs/ServingLib"),
        .package(name: "SubstrateKernel", path: "../../libs/SubstrateKernel"),
        // LatticeLib: the resident Autonomic Governor drives PoolReducer.reduce on
        // a low cadence (novel-token merge-back). App→lib layering
        // (downstream→upstream), no inversion.

        .package(name: "LatticeLib", path: "../../libs/LatticeLib"),
        // EideticLib: maintenance FDC reclassification uses the same deterministic
        // text->anchor seam as GeniusLocusKit capture. Declared explicitly so
        // AriaMCP does not rely on GeniusLocusKit's transitive dependency.
        .package(name: "EideticLib", path: "../../libs/EideticLib"),
        // ConvergenceKit: EstateStatusSyncTests import NoSyncEngine (ConvergenceKitNone)
        // to force-test the sync vocabulary. The AriaMCP library reaches
        // sync state through GeniusLocusKit.syncStateToken — ConvergenceKit is a test-only
        // dep here. App → kit layering (downstream→upstream), no inversion.
        .package(name: "ConvergenceKit", path: "../ConvergenceKit"),
        // QueueKit: DreamRunnerTests import DrainLease directly to test the stampede-
        // prevention lease predicate. QueueKit is a transitive dep via
        // GeniusLocusKit, but SPM requires explicit product declarations for test
        // targets that import a product directly. Test-only dep; no layering inversion.
        .package(name: "QueueKit", path: "../QueueKit"),
        // ContextDistillLib: inline distillation for depth:distilled and moot_recall_distilled.
        // AriaMCP builds ContextDistiller(referenceExpansionLimits:) and calls .distill(...)
        // at read time instead of reading a stored distilled column.
        // Lib→kit layering (upstream → downstream), no inversion.
        .package(name: "ContextDistillLib", path: "../../libs/ContextDistillLib"),
        // FactExtractionKit: AriaResident holds a (any FactExtractor)? in ResidentConfig
        // and activates it at estate open; GeniusLocusKit's duty queue runs the batch.
        // App → kit layering (downstream→upstream), no inversion.
        .package(name: "FactExtractionKit", path: "../FactExtractionKit"),
        // ModelRuntimeKit: the process's model placements (ModelPlacements) that
        // moot_estate_status reports as fact_models. App → kit layering, no inversion.
        .package(name: "ModelRuntimeKit", path: "../ModelRuntimeKit"),
    ],
    targets: targets
)
