// swift-tools-version:6.2
//
// CorpusKit -- retrieval-augmented generation storage and retrieval.
//
// Products:
//   CorpusKit                 -- canonical-content engine, BM25 and vector retrieval,
//                                optional standalone passages (trait StandalonePassages),
//                                tokenizer protocols, and the 1.0 standalone
//                                compatibility surface
//   CorpusKitProviders        -- text embedding providers and their tokenizers
//   CorpusKitWholeRecordDense -- whole-record float query surface: `package`
//                                extensions of Corpus and CorpusContentEngine, plus
//                                FloatLaneOutcome
//
// Providers are a separate product so the core kit stays small. Consumers that
// only need content storage and BM25 do not pull in model assets.
//
// Compile-time switches (Swift package traits):
//
//   StandalonePassages  (defines CORPUSKIT_STANDALONE_PASSAGES)
//       Compiles standalone token-window passage indexing. Off by default;
//       GeniusLocusKit and MOOTx01 leave it disabled. The extra test set
//       that moot-test.json beside this file declares (`extra-test-traits`)
//       turns it on.
//
//   AppleEncoders  (defines APPLE_ENCODERS; Swift-only)
//       Compiles NLContextualEmbeddingProvider, NLEmbeddingProvider,
//       AppleNLProvider, and NeuralEmbedProvider. Off by default: kept for an
//       Apple NaturalLanguage improvement or a device class that cannot host a
//       Core AI encoder. Enable by selecting the trait on the Swift build.
//       moot-test.json beside this file runs the trait's suites as an extra test set
//       (`extra-test-traits`) once, in the unit group only, filtered to the Apple NL
//       suites, and also lists the trait as `known-off`, so
//       `make check` with GROUP unset builds it in one extra unit pass.

import PackageDescription
import Foundation

let package = Package(
    name: "CorpusKit",
    platforms: [
        .macOS("27.0"),
        .iOS("27.0"),
    ],
    products: [
        .library(name: "CorpusKit", targets: ["CorpusKit"]),
        .library(name: "CorpusKitSchemaMigrations", targets: ["CorpusKitSchemaMigrations"]),
        .library(name: "CorpusKitProviders", targets: ["CorpusKitProviders"]),
        // The whole-record dense float query surface: `package` extensions of
        // Corpus and CorpusContentEngine plus FloatLaneOutcome.
        .library(name: "CorpusKitWholeRecordDense", targets: ["CorpusKitWholeRecordDense"]),
    ],
    traits: [
        .trait(
            name: "StandalonePassages",
            description: "Compile optional standalone token-window passage indexing. GeniusLocusKit/MOOTx01 intentionally leaves this trait disabled."
        ),
        .trait(
            name: "AppleEncoders",
            description: "Compile Apple NL embedding providers (NLContextualEmbeddingProvider, NLEmbeddingProvider, AppleNLProvider, NeuralEmbedProvider). Off by default; retained in case Apple improves the NaturalLanguage framework, or for a device class that cannot host a Core AI encoder. Swift-only. Defines APPLE_ENCODERS. moot-test.json runs its tests as an extra test set and lists it as known-off, so `make check` and `make zone-check` with GROUP unset also build it in one extra unit pass."
        ),
    ],
    dependencies: [
        .package(name: "MootProductIdentity", path: "../../libs/MootProductIdentity"),
        .package(path: "../../libs/SubstrateTypes"),
        // SubstrateLib: MerkleHash.leaf for the ContentHashProvider callback
        // that HashingRowStore invokes on every chunk insert.
        // Authority: in-repository dependency direction + node-tree integrity.
        .package(path: "../../libs/SubstrateLib"),
        // SubstrateKernel: float-vector ops (l2Norm, l2Normalize, dot,
        // cosine) are the canonical conformance-gated implementations.
        // CorpusKitProviders consumes FloatVecOps; higher kits must call the
        // substrate, not inline their own math.
        // Repository-owned dependencies use local package paths.
        .package(path: "../../libs/SubstrateKernel"),
        .package(path: "../../libs/SubstrateML"),
        .package(path: "../../libs/EngramLib"),
        .package(path: "../../libs/EideticLib"),
        // IntellectusLib: zero-dependency telemetry leaf. When monitoring is
        // disabled (default), the report call is a single Atomic<Bool> load.
        .package(path: "../../libs/IntellectusLib"),
        .package(path: "../PersistenceKit"),
        .package(path: "../ConvergenceKit"),
        .package(path: "../SynapseKit"),
        // QueueKit: CorpusKit owns its ingest queue and drain worker pool. It
        // mounts a QueueKit-backed encode queue and drains it directly, so a
        // Corpus can queue, drain, and encode with no GeniusLocusKit.
        // QueueKit is a low-level primitive (SubstrateTypes + PersistenceKit +
        // IntellectusLib); CorpusKit → QueueKit is downstream→upstream.
        // Authority: in-repository dependency direction.
        .package(path: "../QueueKit"),
        // ModelRuntimeKit: the process's model loading rules (ModelProcessPolicy:
        // the engine refusal rule the Core AI encoders' ladder reads) and the
        // model host's protocols CorpusKitProviders' encoders are hosted under.
        // ModelRuntimeKit depends only on libs, never on CorpusKit: no cycle.
        .package(path: "../ModelRuntimeKit"),
        .package(url: "https://github.com/apple/swift-crypto.git", from: "4.0.0"),
    ],
    targets: [
        .target(
            name: "CorpusKitSchemaMigrations",
            dependencies: [
                "CorpusKit", "SynapseKit", "SubstrateTypes",
                .product(name: "PersistenceKit", package: "PersistenceKit"),
                .product(name: "PersistenceKitSchemaMigrations", package: "PersistenceKit"),
                .product(name: "QueueKit", package: "QueueKit"),
            ],
            path: "Sources/CorpusKitSchemaMigrations",
            swiftSettings: [.define("CORPUSKIT_STANDALONE_PASSAGES", .when(traits: ["StandalonePassages"]))]
        ),
        .target(
            name: "CorpusKit",
            dependencies: [
                .product(name: "MootProductIdentity", package: "MootProductIdentity"),
                "SubstrateTypes", "SubstrateLib", "SubstrateKernel",
                "SubstrateML",
                "EngramLib",
                .product(name: "EideticLib", package: "EideticLib"),
                // IntellectusLib telemetry. Off by default; a single Atomic<Bool>
                // load on the disabled path.
                .product(name: "IntellectusLib", package: "IntellectusLib"),
                .product(name: "PersistenceKit", package: "PersistenceKit"),
                // PersistenceKitInMemory backs the Corpus ingest queue with a
                // transient in-memory backend (no estate file directory; works
                // for in-memory corpora).
                .product(name: "PersistenceKitInMemory", package: "PersistenceKit"),
                // PersistenceKitSQLite: CorpusKit's mountIngestQueue opens the shared
                // encrypted queue.sqlite sibling via SQLiteStorage(configuration:). This
                // is the same encrypted SQLite the estate itself uses; queueSibling
                // derives the sibling config (path + encryption key) so the queue.sqlite
                // is never plaintext beside a plaintext estate.
                // Authority: in-repository dependency direction.
                .product(name: "PersistenceKitSQLite", package: "PersistenceKit"),
                .product(name: "ConvergenceKit", package: "ConvergenceKit"),
                // ConvergenceKitFederation: Corpus.expunge drops the erased source's
                // queued `chunks` payloads from the Federation outbox
                // (FedOutboxStore.deleteEntries, FederationSyncEngine.outboxTable).
                // Authority: in-repository dependency direction (CorpusKit is
                // downstream of ConvergenceKit).
                .product(name: "ConvergenceKitFederation", package: "ConvergenceKit"),
                "SynapseKit",
                // QueueKit backs the Corpus-owned ingest queue and drain worker pool.
                .product(name: "QueueKit", package: "QueueKit"),
                .product(name: "Crypto", package: "swift-crypto"),
            ],
            path: "Sources/CorpusKit",
            swiftSettings: [
                .define(
                    "CORPUSKIT_STANDALONE_PASSAGES",
                    .when(traits: ["StandalonePassages"])
                ),
            ]
        ),
        // The whole-record dense float query surface: `package` extensions of
        // Corpus and CorpusContentEngine plus FloatLaneOutcome.
        .target(
            name: "CorpusKitWholeRecordDense",
            dependencies: [
                .product(name: "MootProductIdentity", package: "MootProductIdentity"),
                "CorpusKit",
                "SynapseKit",
                .product(name: "IntellectusLib", package: "IntellectusLib"),
            ],
            path: "Sources/CorpusKitWholeRecordDense"
        ),
        .target(
            name: "CorpusKitProviders",
            dependencies: [
                .product(name: "ModelRuntimeKit", package: "ModelRuntimeKit"),
                .product(name: "ModelRuntimeKitProviders", package: "ModelRuntimeKit"),
                .product(name: "PersistenceKit", package: "PersistenceKit"),
                .product(name: "MootProductIdentity", package: "MootProductIdentity"),
                "CorpusKit",
                "SubstrateTypes",
                // SubstrateKernel supplies the canonical float-vector ops
                // (FloatVecOps.l2Normalize, dot, cosine) that providers
                // must call instead of inlining their own implementations.
                "SubstrateKernel",
                "SubstrateML",
                "EngramLib",
                "SynapseKit",
            ],
            path: "Sources/CorpusKitProviders",
            swiftSettings: [
                // AppleEncoders trait defines APPLE_ENCODERS, which gates the Apple
                // NL providers. Swift-only. Off by default.
                .define("APPLE_ENCODERS", .when(traits: ["AppleEncoders"])),
            ]
        ),
        // Test-support target, shared by the four test targets: the one GlobalTestLock, the fixed
        // instants and texts (`fixedNow`, `DrainTime`) the unit and integration drain-clock suites share,
        // the drain-event waits (`awaitDrainEvent`, `queueTerminalEvents`, `awaitTerminalJobs`), the
        // dense-text fixtures (`denseTestEngine` and its parts) the unit and integration dense suites share,
        // and the call counters, latches and stalls (`CallCount`, `Latch`, `AsyncStall`, `DurationRecorder`)
        // the unit and integration Core AI call gate suites share, the scratch helpers
        // (`TestScratch`, `ScratchDirectoryTrait` and its `.scratchDirectory` trait, `makeScratchStorage`,
        // each in the file named after it) the four test targets share, the fixture work runners
        // (`runBlockingTestWork`, `runCPUBoundTestWork`) the unit and integration targets share, and the
        // sync-engine-state fixtures (`Device`, `makeDevice`, `openDevice`, `reopen`, `twoSlotCorpus`,
        // `TrainingTrace` and their parts; `sourceS`, `textS`, `tIngest`, `tExpunge`) the unit and
        // integration `CorpusSyncEngineStateTests` and the erasure suites share.
        // Not a product and not linked into the library targets. It uses only CorpusKit's public API
        // (no `@testable import`), because the runner also builds every regular target in release.
        .target(
            name: "CorpusKitTestSupport",
            dependencies: [
                "SubstrateTypes",
                "CorpusKit", "SynapseKit", "EngramLib",
                .product(name: "QueueKit", package: "QueueKit"),
                .product(name: "PersistenceKit", package: "PersistenceKit"),
                .product(name: "PersistenceKitInMemory", package: "PersistenceKit"),
                // PersistenceKitSQLite: `makeScratchStorage` opens an on-disk SQLiteStorage.
                .product(name: "PersistenceKitSQLite", package: "PersistenceKit"),
            ],
            path: "Tests/CorpusKitTestSupport",
            // migrateStandaloneProfile opens CorpusPassagesStore only in the passages build.
            swiftSettings: [.define("CORPUSKIT_STANDALONE_PASSAGES", .when(traits: ["StandalonePassages"]))]
        ),
        .testTarget(
            name: "CorpusKitTests",
            dependencies: [
                .product(name: "ModelRuntimeKit", package: "ModelRuntimeKit"),
                .product(name: "ModelRuntimeKitProviders", package: "ModelRuntimeKit"),
                "CorpusKit",
                "CorpusKitProviders",
                "CorpusKitWholeRecordDense",
                // GlobalTestLock, shared with the other three test targets; the drain-event
                // waits and dense-text fixtures, shared with the integration target; the
                // scratch helpers, shared with the other three test targets.
                "CorpusKitTestSupport",
                "SynapseKit",
                .product(name: "PersistenceKitInMemory", package: "PersistenceKit"),
                // PersistenceKitSQLite is required by the chunk HLC round-trip test
                // (ChunkHLCRoundTripTests), which runs through BundleStore's SQLite
                // storage path. It is also required by the InvertedIndexStore tests,
                // whose persistence contract needs a real SQLite backend, not InMemory.
                .product(name: "PersistenceKitSQLite", package: "PersistenceKit"),
                // PersistenceKitTestSupport: the WriteHold decorator that holds an
                // ingest transaction block open (IngestBlockGateTests).
                .product(name: "PersistenceKitTestSupport", package: "PersistenceKit"),
                .product(name: "SubstrateTypes", package: "SubstrateTypes"),
                .product(name: "SubstrateLib", package: "SubstrateLib"),
                // IntellectusLib: no file in this target imports it; the capturing
                // tests are in CorpusKitTelemetryCaptureTests. Kept so the test-target
                // split changes no dependency list.
                .product(name: "IntellectusLib", package: "IntellectusLib"),
                // ConvergenceKit and ConvergenceKitFederation: the expunge outbound
                // drop gate (CorpusErasureSyncTests) declares both outboxes and
                // queues entries in them.
                .product(name: "ConvergenceKit", package: "ConvergenceKit"),
                .product(name: "ConvergenceKitFederation", package: "ConvergenceKit"),
            ],
            path: "Tests/CorpusKitTests",
            resources: [
                // Shared cross-language canonical vectors for the BM25 bit-identity
                // gate. rust/tests/bm25_conformance_test.rs reads the same file via
                // include_bytes! up the tree.
                .copy("../SharedVectors"),
                // Encoder model test fixtures: vocab.txt and a placeholder
                // .aimodel directory for ModelDirectoryResolver tests.
                // The directory is copied to the bundle resource root as
                // "minilm-l6-v2-w60/", the layout the app bundle uses (project.yml
                // copies models to the bundle root). The resolver's bundleSlot checks
                // <bundle.resourcePath>/minilm-l6-v2-w60/.
                // The real .aimodel is never committed; the placeholder confirms
                // directory presence without the binary artifact.
                .copy("../Fixtures/encoder-models/minilm-l6-v2-w60"),
            ],
            swiftSettings: [
                .define(
                    "CORPUSKIT_STANDALONE_PASSAGES",
                    .when(traits: ["StandalonePassages"])
                ),
                // Apple encoder test suites compile only when the matching trait is on.
                .define("APPLE_ENCODERS", .when(traits: ["AppleEncoders"])),
            ]
        ),
        // Tests of the whole-record dense engine.
        .testTarget(
            name: "CorpusKitWholeRecordDenseTests",
            dependencies: [
                "CorpusKit",
                "CorpusKitProviders",
                "CorpusKitWholeRecordDense",
                "SynapseKit",
                "EngramLib",
                // GlobalTestLock and the scratch helpers, shared with the other three test targets.
                "CorpusKitTestSupport",
                .product(name: "PersistenceKitInMemory", package: "PersistenceKit"),
                .product(name: "PersistenceKitSQLite", package: "PersistenceKit"),
                .product(name: "SubstrateTypes", package: "SubstrateTypes"),
                .product(name: "IntellectusLib", package: "IntellectusLib"),
            ],
            path: "Tests/CorpusKitWholeRecordDenseTests",
        ),
        // Tests that acquire GlobalTestLock exclusively to control Intellectus monitoring
        // or install a capturing sink. Shared-only and lock-free float outcome checks
        // live in CorpusKitWholeRecordDenseTests. Every suite here is nested in the
        // `.serialized` parent suite `CorpusKitTelemetryCapture`, so the capture tests
        // run one at a time rather than queueing on the lock.
        .testTarget(
            name: "CorpusKitTelemetryCaptureTests",
            dependencies: [
                "CorpusKit",
                "CorpusKitProviders",
                "CorpusKitWholeRecordDense",
                "CorpusKitTestSupport",
                "SynapseKit",
                "EngramLib",
                .product(name: "PersistenceKitInMemory", package: "PersistenceKit"),
                .product(name: "PersistenceKitSQLite", package: "PersistenceKit"),
                .product(name: "SubstrateTypes", package: "SubstrateTypes"),
                .product(name: "IntellectusLib", package: "IntellectusLib"),
            ],
            path: "Tests/CorpusKitTelemetryCaptureTests"
        ),
    ]
)

// Group targets are absent from unit builds, rather than merely skipped at execution.
if ProcessInfo.processInfo.environment["GROUP"] == "integration" {
    package.targets.append(.testTarget(
        name: "CorpusKitIntegrationTests",
        dependencies: [
            "CorpusKitSchemaMigrations",
            .product(name: "PersistenceKitSchemaMigrations", package: "PersistenceKit"),
            "CorpusKit", "CorpusKitProviders", "CorpusKitWholeRecordDense", "SynapseKit", "EngramLib",
            // GlobalTestLock, for the erasure re-add suite that ingests and the BundleStore list-bind suite;
            // the drain-event waits and dense-text fixtures, for the drain suites; the scratch helpers.
            "CorpusKitTestSupport",
            .product(name: "SubstrateTypes", package: "SubstrateTypes"),
            .product(name: "PersistenceKit", package: "PersistenceKit"),
            .product(name: "PersistenceKitInMemory", package: "PersistenceKit"),
            .product(name: "PersistenceKitSQLite", package: "PersistenceKit"),
            // ConvergenceKit and ConvergenceKitFederation: the erasure fence suite
            // enables a FederationSyncEngine and reads its outbound fence table.
            .product(name: "ConvergenceKit", package: "ConvergenceKit"),
            .product(name: "ConvergenceKitFederation", package: "ConvergenceKit"),
            // QueueKit: the drain suites install an in-memory QueueKit as the engine's ingest queue.
            .product(name: "QueueKit", package: "QueueKit"),
            .product(name: "ModelRuntimeKitTestSupport", package: "ModelRuntimeKit"),
        ],
        path: "Tests/Integration/CorpusKitIntegrationTests",
        // The shared cross-port vectors (chunk HLC backfill, word ranges); the unit
        // target copies the same folder.
        resources: [.copy("../../SharedVectors")],
        // The lane-1 writer twins exercise the optional passage drain only
        // when the same standalone-only trait compiles it into CorpusKit.
        swiftSettings: [
            .define("CORPUSKIT_STANDALONE_PASSAGES", .when(traits: ["StandalonePassages"]))
        ]
    ))
}
if ProcessInfo.processInfo.environment["GROUP"] == "validation" {
    package.targets.append(.testTarget(
        name: "CorpusKitValidationTests",
        dependencies: [
            "CorpusKit", "CorpusKitProviders",
            .product(name: "PersistenceKit", package: "PersistenceKit"),
            .product(name: "PersistenceKitInMemory", package: "PersistenceKit"),
        ],
        path: "Tests/Validation/CorpusKitValidationTests"
    ))
}
