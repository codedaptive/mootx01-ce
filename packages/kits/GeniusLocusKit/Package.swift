// swift-tools-version:6.2
//
// GeniusLocusKit — the composition layer.
//
// GeniusLocusKit assembles three standalone substrate kits — LocusKit
// (spatial / KG), SynapseKit (vectors), CorpusKit (RAG bundles) — into a
// single device-local actor surface that can coordinate N estates.
//
// This package ships that composition: the public actor, the
// EstateHandle value type, the EstateCoordinator (open / close / list /
// per-handle access), the lattice-scoped read fan-out across open
// estates, the unified nine-verb surface, the unified audit log, the
// Brain layer, and the matrix tier.
//
// Composition discipline: GeniusLocusKit depends on the three kits
// through their public products only. It does not import any kit's
// internals, does not modify any of them, and does not assume a
// shared storage backend across estates. Each estate is opened from
// its own manifest with its own injected Storage, mirroring LocusKit's
// dependency-injection convention.
//
// Platforms: macOS 27 / iOS 27 (Apple Silicon). The Rust version lives
// at `rust/` and is conformance-gated against shared test vectors
// per the SubstrateLib pattern.
//
// Logging: Apple OSLog, subsystem "com.mootx01.kit", category
// "GeniusLocusKit".

import PackageDescription
import Foundation

let package = Package(
    name: "GeniusLocusKit",
    platforms: [
        .macOS("27.0"),
        .iOS("27.0"),
    ],
    products: [
        .library(
            name: "GeniusLocusKit",
            targets: ["GeniusLocusKit"]
        ),
        .library(name: "GeniusLocusKitSchemaMigrations", targets: ["GeniusLocusKitSchemaMigrations"]),
        // Maintainer tool: the shared-content scale-qualification driver.
        // A standalone executable (NOT a test) so large-estate qualification
        // runs free of the swiftpm test harness; env-gated exactly like the
        // Rust twin (MOOT_SCF_QUAL_DB names a recoverable clone).
        .executable(
            name: "glk-scale-qual",
            targets: ["GLKScaleQual"]
        ),
    ],
    traits: [
        // Default trait set: every migration capsule, layout and format step.
        //
        // A capsule off by default is a capsule whose tests do not run: a
        // capsule test target compiled without its trait reports zero tests,
        // so the package's own quoted pass count carries no assertion for it.
        // With every step trait default-on, a bare `swift test` in this
        // package runs each GLKMigration*Tests target with a non-zero count.
        //
        // No consumer's resolution changes: a consumer that names traits on
        // this package replaces the default set, and every product manifest
        // selects a MigrationFloor, which enables the steps it needs.
        .default(enabledTraits: [
            "MigrationFlatLayoutToCatalog", "MigrationAppContainerToCatalog",
            "MigrationV1_0ToV1_1", "MigrationV1_4ToV1_5", "MigrationV1_5ToV1_6",
            "MigrationV1_6ToV1_7", "MigrationV1_7ToV1_8", "MigrationV1_8ToV1_9", "MigrationV1_9ToV1_10", "MigrationV1_10ToV1_11", "MigrationV1_11ToV1_12", "MigrationV1_12ToV1_13", "MigrationV1_13ToV1_14", "MigrationV1_14ToV1_15", "MigrationV1_15ToV1_16", "MigrationV1_16ToV1_17", "MigrationV1_17ToV1_18", "MigrationV1_18ToV1_19",
            // Developer is not a default (R-80): this package's own tests turn
            // it on through moot-test.json, and a build that needs developer
            // mode names it.
        ]),
        // Step traits name concrete historical code. Floor traits are the
        // consumer-facing cumulative selection and enable every required step.
        .trait(
            name: "MigrationV1_0ToV1_1",
            description: "Compile the historical GLK 1.0 to 1.1 shared-content migration capsule."
        ),
        .trait(
            name: "MigrationV1_4ToV1_5",
            description: "Compile the GLK 1.4 to 1.5 storage-ledger kit-id migration capsule (SynapseKit ledger rows become SynapseKit rows)."
        ),
        .trait(
            name: "MigrationV1_5ToV1_6",
            description: "Compile the GLK 1.5 to 1.6 migration capsule (drops the retired corpus_index_state.composition_policy column)."
        ),
        .trait(
            name: "MigrationV1_6ToV1_7",
            description: "Compile the GLK 1.6 to 1.7 migration capsule (vacuums the whole-record float rows and the hnsw_graph rows, rebuilds the binary sidecar, releases the float representation claim)."
        ),
        .trait(
            name: "MigrationV1_7ToV1_8",
            description: "Compile the GLK 1.7 to 1.8 migration capsule (seeds fact_extraction = on when absent and stamps the v1_8 estate format)."
        ),
        .trait(
            name: "MigrationV1_8ToV1_9",
            description: "Compile the GLK 1.8 to 1.9 migration capsule (seeds the five remaining preferences on when absent, creates recall_ratings and stamps the v1_9 estate format)."
        ),
        .trait(name: "MigrationV1_9ToV1_10", description: "Offline matrix BLOB retirement and record rebuild."),
        .trait(name: "MigrationV1_10ToV1_11", description: "Offline fact derivation schema upgrade."),
        .trait(name: "MigrationV1_11ToV1_12", description: "Offline wing PPMI lexicon schema upgrade."),
        .trait(name: "MigrationV1_13ToV1_14", description: "Offline derivation marker and worker coordination schema upgrade."),
        .trait(name: "MigrationV1_14ToV1_15", description: "Offline template mask schema upgrade (LocusKit v22, ADR-037)."),
        .trait(name: "MigrationV1_15ToV1_16", description: "Offline derivation quality rank schema upgrade (GeniusLocusKitDerivations v2)."),
        .trait(name: "MigrationV1_16ToV1_17", description: "Offline grant wire-form conversion (grants scope_json/lifetime_json to the type-tagged form, R-42)."),
        .trait(name: "MigrationV1_17ToV1_18", description: "Offline tombstone shared-rows marking (every CorpusKit tombstone without bit 16 gains it, so CorpusKit's release sweep deletes the shared-family rows it kept, R-71)."),
        .trait(name: "MigrationV1_18ToV1_19", description: "Offline posture declaration stamp hop (stamps estate format 1.19 and writes nothing else)."),
        .trait(name: "MigrationFloor1_18", description: "Support estate format 1.18.", enabledTraits: ["MigrationV1_18ToV1_19"]),
        .trait(name: "MigrationFloor1_17", description: "Support estate format 1.17.", enabledTraits: ["MigrationV1_17ToV1_18", "MigrationV1_18ToV1_19"]),
        .trait(name: "MigrationFloor1_16", description: "Support estate format 1.16.", enabledTraits: ["MigrationV1_16ToV1_17", "MigrationV1_17ToV1_18", "MigrationV1_18ToV1_19"]),
        .trait(name: "MigrationFloor1_15", description: "Support estate format 1.15.", enabledTraits: ["MigrationV1_15ToV1_16", "MigrationV1_16ToV1_17", "MigrationV1_17ToV1_18", "MigrationV1_18ToV1_19"]),
        .trait(name: "MigrationFloor1_14", description: "Support estate format 1.14.", enabledTraits: ["MigrationV1_14ToV1_15", "MigrationV1_15ToV1_16", "MigrationV1_16ToV1_17", "MigrationV1_17ToV1_18", "MigrationV1_18ToV1_19"]),
        .trait(name: "MigrationFloor1_13", description: "Support estate format 1.13.", enabledTraits: ["MigrationV1_13ToV1_14", "MigrationV1_14ToV1_15", "MigrationV1_15ToV1_16", "MigrationV1_16ToV1_17", "MigrationV1_17ToV1_18", "MigrationV1_18ToV1_19"]),
        .trait(name: "MigrationV1_12ToV1_13", description: "Offline canonical fact value schema upgrade."),
        .trait(name: "MigrationFloor1_12", description: "Support estate format 1.12.", enabledTraits: ["MigrationV1_12ToV1_13", "MigrationV1_13ToV1_14", "MigrationV1_14ToV1_15", "MigrationV1_15ToV1_16", "MigrationV1_16ToV1_17", "MigrationV1_17ToV1_18", "MigrationV1_18ToV1_19"]),
        .trait(name: "MigrationFloor1_11", description: "Support estate format 1.11.", enabledTraits: ["MigrationV1_11ToV1_12", "MigrationV1_12ToV1_13", "MigrationV1_13ToV1_14", "MigrationV1_14ToV1_15", "MigrationV1_15ToV1_16", "MigrationV1_16ToV1_17", "MigrationV1_17ToV1_18", "MigrationV1_18ToV1_19"]),
        .trait(name: "MigrationFloor1_8", description: "Support estate format 1.8.", enabledTraits: ["MigrationV1_8ToV1_9", "MigrationV1_9ToV1_10", "MigrationV1_10ToV1_11", "MigrationV1_11ToV1_12", "MigrationV1_12ToV1_13", "MigrationV1_13ToV1_14", "MigrationV1_14ToV1_15", "MigrationV1_15ToV1_16", "MigrationV1_16ToV1_17", "MigrationV1_17ToV1_18", "MigrationV1_18ToV1_19"]),
        .trait(name: "MigrationFloor1_9", description: "Support estate format 1.9.", enabledTraits: ["MigrationV1_9ToV1_10", "MigrationV1_10ToV1_11", "MigrationV1_11ToV1_12", "MigrationV1_12ToV1_13", "MigrationV1_13ToV1_14", "MigrationV1_14ToV1_15", "MigrationV1_15ToV1_16", "MigrationV1_16ToV1_17", "MigrationV1_17ToV1_18", "MigrationV1_18ToV1_19"]),
        .trait(name: "MigrationFloor1_10", description: "Support estate format 1.10.", enabledTraits: ["MigrationV1_10ToV1_11", "MigrationV1_11ToV1_12", "MigrationV1_12ToV1_13", "MigrationV1_13ToV1_14", "MigrationV1_14ToV1_15", "MigrationV1_15ToV1_16", "MigrationV1_16ToV1_17", "MigrationV1_17ToV1_18", "MigrationV1_18ToV1_19"]),
        .trait(
            name: "MigrationFlatLayoutToCatalog",
            description: "Compile the flat-layout to catalog-layout adoption for offline upgrade (moves a pre-catalog estate from the configuration directory into databases/default/)."
        ),
        // Layout capsule for the app: a pre-catalog Apple app kept its estate
        // at <Application Support>/mootx01/mootx01.sqlite inside its container;
        // the catalog places it at databases/default/estate.sqlite. Same
        // floors as the flat capsule, same retirement.
        .trait(
            name: "MigrationAppContainerToCatalog",
            description: "Compile the app-container to catalog-layout capsule (moves a pre-catalog app estate from <Application Support>/mootx01/mootx01.sqlite into databases/default/estate.sqlite)."
        ),
        // Floors 1.1 through 1.4 compile the same three capsules: the 1.1->1.2
        // column is added by CorpusKit's own ladder at open, the 1.2->1.3 column
        // was removed by schema v19, and the 1.3->1.4 setting retired with the
        // index composition policy, so the 1.4->1.5 capsule runs directly on
        // any of those stamps; the 1.5->1.6, 1.6->1.7, 1.7->1.8 and 1.8->1.9
        // capsules follow it.
        .trait(
            name: "MigrationFloor1_0",
            description: "Support estates as old as GLK format 1.0.",
            enabledTraits: ["MigrationV1_0ToV1_1", "MigrationV1_4ToV1_5", "MigrationV1_5ToV1_6", "MigrationV1_6ToV1_7", "MigrationV1_7ToV1_8", "MigrationV1_8ToV1_9", "MigrationV1_9ToV1_10", "MigrationV1_10ToV1_11", "MigrationV1_11ToV1_12", "MigrationV1_12ToV1_13", "MigrationV1_13ToV1_14", "MigrationV1_14ToV1_15", "MigrationV1_15ToV1_16", "MigrationV1_16ToV1_17", "MigrationV1_17ToV1_18", "MigrationV1_18ToV1_19", "MigrationFlatLayoutToCatalog", "MigrationAppContainerToCatalog"]
        ),
        .trait(
            name: "MigrationFloor1_1",
            description: "Support estates as old as GLK format 1.1 (skips the 1.0->1.1 shared-content capsule; compiles the 1.4->1.5, 1.5->1.6, 1.6->1.7, 1.7->1.8 and 1.8->1.9 capsules).",
            enabledTraits: ["MigrationV1_4ToV1_5", "MigrationV1_5ToV1_6", "MigrationV1_6ToV1_7", "MigrationV1_7ToV1_8", "MigrationV1_8ToV1_9", "MigrationV1_9ToV1_10", "MigrationV1_10ToV1_11", "MigrationV1_11ToV1_12", "MigrationV1_12ToV1_13", "MigrationV1_13ToV1_14", "MigrationV1_14ToV1_15", "MigrationV1_15ToV1_16", "MigrationV1_16ToV1_17", "MigrationV1_17ToV1_18", "MigrationV1_18ToV1_19", "MigrationFlatLayoutToCatalog", "MigrationAppContainerToCatalog"]
        ),
        .trait(
            name: "MigrationFloor1_2",
            description: "Support estates as old as GLK format 1.2 (compiles the 1.4->1.5, 1.5->1.6, 1.6->1.7, 1.7->1.8 and 1.8->1.9 capsules).",
            enabledTraits: ["MigrationV1_4ToV1_5", "MigrationV1_5ToV1_6", "MigrationV1_6ToV1_7", "MigrationV1_7ToV1_8", "MigrationV1_8ToV1_9", "MigrationV1_9ToV1_10", "MigrationV1_10ToV1_11", "MigrationV1_11ToV1_12", "MigrationV1_12ToV1_13", "MigrationV1_13ToV1_14", "MigrationV1_14ToV1_15", "MigrationV1_15ToV1_16", "MigrationV1_16ToV1_17", "MigrationV1_17ToV1_18", "MigrationV1_18ToV1_19", "MigrationFlatLayoutToCatalog", "MigrationAppContainerToCatalog"]
        ),
        .trait(
            name: "MigrationFloor1_3",
            description: "Support estates as old as GLK format 1.3 (compiles the 1.4->1.5, 1.5->1.6, 1.6->1.7, 1.7->1.8 and 1.8->1.9 capsules).",
            enabledTraits: ["MigrationV1_4ToV1_5", "MigrationV1_5ToV1_6", "MigrationV1_6ToV1_7", "MigrationV1_7ToV1_8", "MigrationV1_8ToV1_9", "MigrationV1_9ToV1_10", "MigrationV1_10ToV1_11", "MigrationV1_11ToV1_12", "MigrationV1_12ToV1_13", "MigrationV1_13ToV1_14", "MigrationV1_14ToV1_15", "MigrationV1_15ToV1_16", "MigrationV1_16ToV1_17", "MigrationV1_17ToV1_18", "MigrationV1_18ToV1_19", "MigrationFlatLayoutToCatalog", "MigrationAppContainerToCatalog"]
        ),
        .trait(
            name: "MigrationFloor1_4",
            description: "Support estates as old as GLK format 1.4 (compiles the 1.4->1.5 storage-ledger kit-id capsule, the 1.5->1.6 capsule, the 1.6->1.7 capsule, the 1.7->1.8 capsule and the 1.8->1.9 capsule).",
            enabledTraits: ["MigrationV1_4ToV1_5", "MigrationV1_5ToV1_6", "MigrationV1_6ToV1_7", "MigrationV1_7ToV1_8", "MigrationV1_8ToV1_9", "MigrationV1_9ToV1_10", "MigrationV1_10ToV1_11", "MigrationV1_11ToV1_12", "MigrationV1_12ToV1_13", "MigrationV1_13ToV1_14", "MigrationV1_14ToV1_15", "MigrationV1_15ToV1_16", "MigrationV1_16ToV1_17", "MigrationV1_17ToV1_18", "MigrationV1_18ToV1_19", "MigrationFlatLayoutToCatalog", "MigrationAppContainerToCatalog"]
        ),
        .trait(
            name: "MigrationFloor1_5",
            description: "Support estates as old as GLK format 1.5 (compiles the 1.5->1.6 column-drop capsule, the 1.6->1.7 vacuum capsule, the 1.7->1.8 seed capsule and the 1.8->1.9 preference-seed capsule).",
            enabledTraits: ["MigrationV1_5ToV1_6", "MigrationV1_6ToV1_7", "MigrationV1_7ToV1_8", "MigrationV1_8ToV1_9", "MigrationV1_9ToV1_10", "MigrationV1_10ToV1_11", "MigrationV1_11ToV1_12", "MigrationV1_12ToV1_13", "MigrationV1_13ToV1_14", "MigrationV1_14ToV1_15", "MigrationV1_15ToV1_16", "MigrationV1_16ToV1_17", "MigrationV1_17ToV1_18", "MigrationV1_18ToV1_19", "MigrationFlatLayoutToCatalog", "MigrationAppContainerToCatalog"]
        ),
        .trait(
            name: "MigrationFloor1_6",
            description: "Support estates as old as GLK format 1.6 (compiles the 1.6->1.7 whole-record float vacuum capsule, the 1.7->1.8 fact-extraction seed capsule and the 1.8->1.9 preference-seed capsule).",
            enabledTraits: ["MigrationV1_6ToV1_7", "MigrationV1_7ToV1_8", "MigrationV1_8ToV1_9", "MigrationV1_9ToV1_10", "MigrationV1_10ToV1_11", "MigrationV1_11ToV1_12", "MigrationV1_12ToV1_13", "MigrationV1_13ToV1_14", "MigrationV1_14ToV1_15", "MigrationV1_15ToV1_16", "MigrationV1_16ToV1_17", "MigrationV1_17ToV1_18", "MigrationV1_18ToV1_19", "MigrationFlatLayoutToCatalog", "MigrationAppContainerToCatalog"]
        ),
        .trait(
            name: "MigrationFloor1_7",
            description: "Support estates as old as GLK format 1.7 (compiles the 1.7->1.8 fact-extraction-setting seed capsule and the 1.8->1.9 preference-seed capsule).",
            enabledTraits: ["MigrationV1_7ToV1_8", "MigrationV1_8ToV1_9", "MigrationV1_9ToV1_10", "MigrationV1_10ToV1_11", "MigrationV1_11ToV1_12", "MigrationV1_12ToV1_13", "MigrationV1_13ToV1_14", "MigrationV1_14ToV1_15", "MigrationV1_15ToV1_16", "MigrationV1_16ToV1_17", "MigrationV1_17ToV1_18", "MigrationV1_18ToV1_19"]
        ),
        // Apple encoder providers (NLContextualEmbedding, NLEmbedding, NeuralEmbed).
        // Off by default: retained in case Apple improves the NaturalLanguage framework,
        // or for a device class that cannot host a Core AI encoder. Mirror of
        // CorpusKit's AppleEncoders trait and APPLE_ENCODERS Swift define.
        // Enable: --traits AppleEncoders.
        .trait(
            name: "AppleEncoders",
            description: "Compile apple-nl-v1 and neural-embed-v1 provisioning paths in EstateLifecycle. Off by default; retained for device classes that cannot host Core AI encoders or when the NaturalLanguage framework improves. Enable: --traits AppleEncoders."
        ),
        .trait(
            name: "CrossEncoder",
            description: "Compile the cross-encoder scorer load (PairScorerFactory over Core AI) behind the retrieval-time rerank stage. Off by default in the kit; enabled by the product targets. Defines MOOTX01_CROSS_ENCODER."
        ),
        // DEVELOPER MODE emits the current "best" version of the search
        // results and dumps all the signals to a log file, so the math can
        // be analysed for improvements without re-running the data. Its
        // answers may differ from non-developer mode; that is EXPECTED
        // BEHAVIOUR, because new algorithms are tested in developer mode
        // without breaking the main product behaviour.
        // Developer: the recall signal log (RecallSignalLog.swift, the
        // Ranker's writer, the estate's configured path) — developer mode,
        // for the formula research over the benchmark harness. Off by default
        // (R-80): this package's own tests enable it through moot-test.json,
        // the benchmark harness names it on the product, and a shipping build
        // never does. Twin of the Rust
        // feature `developer`.
        .trait(
            name: "Developer",
            description: "Compile developer mode: the recall signal log and its configuration. Defines MOOTX01_DEVELOPER. Never enabled by a shipping build."
        ),
    ],
    dependencies: [
        .package(name: "AriaLexiconLib", path: "../../libs/AriaLexiconLib"),
        // Foundation libraries below GeniusLocusKit (no kit dependencies); no inversion.
        .package(path: "../../libs/SubstrateKernel"),
        .package(path: "../../libs/SubstrateTypes"),
        .package(path: "../../libs/MootProductIdentity"),
        // EstateEncryption: the estate file classification (plaintext or
        // ciphertext by header) and the harness key file that
        // `EstateOpenPosture` decides the at-rest posture from. A library below
        // the kit (it depends on PersistenceKit only); no inversion.
        .package(name: "EstateEncryption", path: "../../libs/EstateEncryption"),
        .package(name: "LocusKit", path: "../LocusKit"),
        .package(name: "SynapseKit", path: "../SynapseKit"),
        // CorpusKit traits follow this package's: AppleEncoders compiles the
        // Apple NL providers in CorpusKitProviders.
        .package(name: "CorpusKit", path: "../CorpusKit", traits: [
            // AppleEncoders compiles AppleNLProvider and NeuralEmbedProvider in
            // CorpusKitProviders, which EstateLifecycle wires under APPLE_ENCODERS.
            .trait(name: "AppleEncoders", condition: .when(traits: ["AppleEncoders"])),
        ]),
        .package(name: "PersistenceKit", path: "../PersistenceKit"),
        .package(name: "SQLCipher", path: "../../libs/SQLCipher"),
        // EideticLib: the deterministic FDC text-to-anchor utility. GeniusLocusKit's
        // capture_with_mode seam classifies the lattice anchor via EideticLib.lookup
        // when the incoming frame carries the unclassified sentinel "000" and has
        // non-empty content — the one-door principle (all capture paths classify once,
        // here). Per in-repository dependency direction; layering is
        // EideticLib → LatticeLib (below GLK), no inversion.
        .package(name: "EideticLib", path: "../../libs/EideticLib"),
        // LatticeLib: QID/FDC taxonomy and word-class symbols are imported
        // through EideticLib is insufficient when GeniusLocusKit is linked as
        // a dynamic product by an Xcode application target.
        .package(name: "LatticeLib", path: "../../libs/LatticeLib"),
        // QueueKit is the twelfth kit in the graph.
        // GeniusLocusKit consumes it as the single-serial-dispatch substrate for
        // standing signals: scheduler enqueues jobs through QueueKit; a
        // single drainer applies them through the propose verb.
        .package(name: "QueueKit", path: "../QueueKit"),
        // SubstrateML (Layer 3 algorithms) is required by GeniusLocusKit so
        // MatrixTier.rebuildTemporal can call TemporalCausalityFold — the
        // canonical T-matrix population engine (cookbook §6.4).
        // Layering: GeniusLocusKit (composition) → SubstrateML (algorithms) does
        // NOT invert — SubstrateML is below GeniusLocusKit in the kit graph.
        .package(path: "../../libs/SubstrateML"),
        // ContextDistillLib: the deterministic dense-context distiller.
        // GeniusLocusKit's recall hydration renders the `distilled`
        // representation at read time by calling ContextDistiller (nothing is
        // stored). Layering:
        // ContextDistillLib is foundation tier (zero kit deps); no inversion.
        .package(path: "../../libs/ContextDistillLib"),
        // Provider-neutral contract for distilled, source-grounded KGFact
        // extraction. Concrete Apple and worker runtimes live in provider
        // targets; GLK owns only activation, duty orchestration and filing.
        .package(path: "../FactExtractionKit"),
        .package(path: "../ModelRuntimeKit"),
        // IntellectusLib is the zero-dependency telemetry floor. GeniusLocusKit
        // emits per-estate rollup metrics at open/close/provision/quiesce/drain
        // and at the verb-error boundary. When monitoring is
        // disabled (the default), each emit is a single Atomic<Bool> load —
        // zero allocation, no lock, results byte-identical to the pre-telemetry
        // code. Per in-repository dependency direction: layering is
        // GeniusLocusKit (composition) → IntellectusLib (floor). No inversion.
        .package(name: "IntellectusLib", path: "../../libs/IntellectusLib"),
        // ConvergenceKit: sync-backend abstraction. GeniusLocusKit stores the
        // active sync engine per estate and exposes its state through
        // syncState(for:) so ARIA surfaces can report honest sync status.
        // Layering: GeniusLocusKit (composition) → ConvergenceKit (sync tier)
        // does NOT invert. ConvergenceKit has no dependency on GLK.
        // Per in-repository dependency direction.
        .package(name: "ConvergenceKit", path: "../ConvergenceKit"),
    ],
    targets: [
        .executableTarget(
            name: "GLKScaleQual",
            dependencies: [
                .product(name: "PersistenceKitSchemaMigrations", package: "PersistenceKit"),
                "GeniusLocusKit",
                "GeniusLocusKitSchemaMigrations",
                .product(name: "CorpusKit", package: "CorpusKit"),
                .product(name: "CorpusKitProviders", package: "CorpusKit"),
                .product(name: "CorpusKitWholeRecordDense", package: "CorpusKit"),
                .product(name: "LocusKit", package: "LocusKit"),
                .product(name: "PersistenceKit", package: "PersistenceKit"),
                .product(name: "PersistenceKitSQLite", package: "PersistenceKit"),
            ],
            path: "Sources/GLKScaleQual",
            swiftSettings: [
                .define(
                    "GLK_MIGRATION_V1_0_TO_V1_1",
                    .when(traits: ["MigrationV1_0ToV1_1"])
                ),
                .define("MOOTX01_CROSS_ENCODER", .when(traits: ["CrossEncoder"])),
            ]
        ),
        .target(
            name: "GeniusLocusKitSchemaMigrations",
            dependencies: [
                .product(name: "PersistenceKitInMemory", package: "PersistenceKit"),
                .product(name: "PersistenceKitPostgreSQL", package: "PersistenceKit"),
                .product(name: "PersistenceKitSQLite", package: "PersistenceKit"),
                "GeniusLocusKit",
                .product(name: "ConvergenceKitSchemaMigrations", package: "ConvergenceKit"),
                .product(name: "CorpusKit", package: "CorpusKit"),
                .product(name: "CorpusKitProviders", package: "CorpusKit"),
                .product(name: "CorpusKitSchemaMigrations", package: "CorpusKit"),
                .product(name: "FactExtractionKit", package: "FactExtractionKit"),
                .product(name: "LocusKit", package: "LocusKit"),
                // LocusKitSchemaMigrations: the 1.13→1.14 and 1.14→1.15 capsules climb
                // LocusKit through its own upgrade routine (LOCUSKIT_SPEC).
                .product(name: "LocusKitSchemaMigrations", package: "LocusKit"),
                .product(name: "MootProductIdentity", package: "MootProductIdentity"),
                .product(name: "PersistenceKit", package: "PersistenceKit"),
                .product(name: "PersistenceKitSchemaMigrations", package: "PersistenceKit"),
                .product(name: "QueueKit", package: "QueueKit"),
                .product(name: "SubstrateTypes", package: "SubstrateTypes"),
                .product(name: "SynapseKit", package: "SynapseKit"),
            ],
            path: "Sources/GeniusLocusKitSchemaMigrations",
            swiftSettings: [
                .define("GLK_MIGRATION_FLAT_LAYOUT_TO_CATALOG", .when(traits: ["MigrationFlatLayoutToCatalog"])),
                .define("MOOTX01_CROSS_ENCODER", .when(traits: ["CrossEncoder"])),
                .define("GLK_MIGRATION_V1_9_TO_V1_10", .when(traits: ["MigrationV1_9ToV1_10"])),
                .define("GLK_MIGRATION_V1_10_TO_V1_11", .when(traits: ["MigrationV1_10ToV1_11"])),
                .define("GLK_MIGRATION_V1_11_TO_V1_12", .when(traits: ["MigrationV1_11ToV1_12"])),
                .define("GLK_MIGRATION_V1_13_TO_V1_14", .when(traits: ["MigrationV1_13ToV1_14"])),
                .define("GLK_MIGRATION_V1_14_TO_V1_15", .when(traits: ["MigrationV1_14ToV1_15"])),
                .define("GLK_MIGRATION_V1_15_TO_V1_16", .when(traits: ["MigrationV1_15ToV1_16"])),
                .define("GLK_MIGRATION_V1_16_TO_V1_17", .when(traits: ["MigrationV1_16ToV1_17"])),
                .define("GLK_MIGRATION_V1_17_TO_V1_18", .when(traits: ["MigrationV1_17ToV1_18"])),
                .define("GLK_MIGRATION_V1_18_TO_V1_19", .when(traits: ["MigrationV1_18ToV1_19"])),
                .define("GLK_MIGRATION_V1_12_TO_V1_13", .when(traits: ["MigrationV1_12ToV1_13"])),
                .define(
                    "GLK_MIGRATION_V1_0_TO_V1_1",
                    .when(traits: ["MigrationV1_0ToV1_1"])
                ),
                .define(
                    "GLK_MIGRATION_V1_4_TO_V1_5",
                    .when(traits: ["MigrationV1_4ToV1_5"])
                ),
                .define(
                    "GLK_MIGRATION_V1_5_TO_V1_6",
                    .when(traits: ["MigrationV1_5ToV1_6"])
                ),
                .define(
                    "GLK_MIGRATION_V1_6_TO_V1_7",
                    .when(traits: ["MigrationV1_6ToV1_7"])
                ),
                .define(
                    "GLK_MIGRATION_V1_7_TO_V1_8",
                    .when(traits: ["MigrationV1_7ToV1_8"])
                ),
                .define(
                    "GLK_MIGRATION_V1_8_TO_V1_9",
                    .when(traits: ["MigrationV1_8ToV1_9"])
                ),
                .define(
                    "GLK_MIGRATION_APP_CONTAINER_TO_CATALOG",
                    .when(traits: ["MigrationAppContainerToCatalog"])
                ),
            ]
        ),
        .target(
            name: "GeniusLocusKit",
            dependencies: [
                .product(name: "AriaLexiconLib", package: "AriaLexiconLib"),
                .product(name: "SubstrateKernel", package: "SubstrateKernel"),
                .product(name: "SubstrateTypes", package: "SubstrateTypes"),
                .product(name: "MootProductIdentity", package: "MootProductIdentity"),
                .product(name: "EstateEncryption", package: "EstateEncryption"),
                .product(name: "LocusKit", package: "LocusKit"),
                .product(name: "SynapseKit", package: "SynapseKit"),
                .product(name: "CorpusKit", package: "CorpusKit"),
                // CorpusKitProviders: the concrete embedding providers. GLK's
                // provision path defaults the Corpus to CorpusEnsemble.defaultEnsemble()
                // (RI + LSA), which NEWs concrete providers — the composition layer
                // needs the providers product. Dependency per in-repository dependency
                // direction; layering is upstream→downstream (CorpusKitProviders ← GeniusLocusKit),
                // no inversion.
                .product(name: "CorpusKitProviders", package: "CorpusKit"),
                // CorpusKitWholeRecordDense: the float query surface the
                // unionBest whole-record lane reads.
                .product(name: "CorpusKitWholeRecordDense", package: "CorpusKit"),
                .product(name: "PersistenceKit", package: "PersistenceKit"),
                .product(name: "PersistenceKitInMemory", package: "PersistenceKit"),
                // PersistenceKitReplication (§5 full-snapshot flush/hydrate).
                // Required by GeniusLocusKit+openInMemory.swift — open(inMemory:owner:hydrateFrom:now:)
                // calls StorageReplicator.hydrate to populate an in-memory estate
                // from a durable backend on launch; flush(from:into:) copies it back.
                // Dependency per in-repository dependency direction. Layering is upstream→downstream
                // (PersistenceKit ← GeniusLocusKit); no inversion.
                .product(name: "PersistenceKitReplication", package: "PersistenceKit"),
                // PersistenceKitSQLite: `ensureScheduler` opens the shared encrypted
                // `queue.sqlite` sibling via `SQLiteStorage(configuration:)` for
                // persistent estates. Same encrypted SQLite
                // the encode stream uses — `queueSibling` derives the sibling config
                // so signal jobs share the per-estate queue.sqlite without a separate
                // file. Dependency per in-repository dependency direction;
                // layering is upstream→downstream (PersistenceKit ← GeniusLocusKit).
                .product(name: "PersistenceKitSQLite", package: "PersistenceKit"),
                .product(name: "QueueKit", package: "QueueKit"),
                .product(name: "SubstrateML", package: "SubstrateML"),
                .product(name: "ContextDistillLib", package: "ContextDistillLib"),
                .product(name: "FactExtractionKit", package: "FactExtractionKit"),
                .product(name: "ModelRuntimeKit", package: "ModelRuntimeKit"),
                // IntellectusLib: per-estate rollup telemetry.
                // Off-path is a single Atomic<Bool> load — zero cost when disabled.
                .product(name: "IntellectusLib", package: "IntellectusLib"),
                // ConvergenceKit: sync-backend protocol + SyncState. GLK stores the
                // active SyncEngine per estate handle and exposes syncState(for:)
                // so honest sync status flows from ConvergenceKit → GLK → ARIA.
                .product(name: "ConvergenceKit", package: "ConvergenceKit"),
                // EideticLib: used by the capture_with_mode seam to classify the
                // lattice anchor at the one capture door (one-door principle).
                .product(name: "EideticLib", package: "EideticLib"),
                // LatticeLib is referenced directly by QID/FDC search paths.
                // Keep it direct so dynamic application linkage exports the
                // symbols instead of relying on EideticLib's transitive edge.
                .product(name: "LatticeLib", package: "LatticeLib"),
            ],
            path: "Sources/GeniusLocusKit",
            swiftSettings: [
                // AppleEncoders: gates apple-nl-v1 and neural-embed-v1 provisioning
                // paths in GeniusLocusKit+wireSubstores.swift. Off by default; retained for device
                // classes that cannot host Core AI encoders. Mirror of CorpusKit
                // AppleEncoders trait.
                .define("APPLE_ENCODERS", .when(traits: ["AppleEncoders"])),
                .define("MOOTX01_CROSS_ENCODER", .when(traits: ["CrossEncoder"])),
                .define("MOOTX01_DEVELOPER", .when(traits: ["Developer"])),
            ]
        ),
        // Fixtures shared by test targets; not a product.
        .target(
            name: "GeniusLocusKitTestSupport",
            dependencies: ["GeniusLocusKit", .product(name: "PersistenceKit", package: "PersistenceKit"),
                .product(name: "SubstrateTypes", package: "SubstrateTypes"),
                .product(name: "LocusKit", package: "LocusKit"), .product(name: "PersistenceKitInMemory", package: "PersistenceKit"),
                .product(name: "CorpusKit", package: "CorpusKit"),
                .product(name: "PersistenceKitSQLite", package: "PersistenceKit"),
                .product(name: "QueueKit", package: "QueueKit"),
                .product(name: "SQLCipher", package: "SQLCipher"),
                // SynapseKit (and EngramLib through it): `HashFloatProvider` is an
                // `EmbeddingProvider` that returns an `Engram`.
                .product(name: "SynapseKit", package: "SynapseKit")],
            path: "Tests/GeniusLocusKitTestSupport"
        ),
        .testTarget(
            name: "GeniusLocusKitSyncTests",
            dependencies: ["GeniusLocusKit", "GeniusLocusKitSchemaMigrations", "GeniusLocusKitTestSupport",
                .product(name: "LocusKit", package: "LocusKit"),
                .product(name: "LatticeLib", package: "LatticeLib"),
                .product(name: "FactExtractionKit", package: "FactExtractionKit"),
                .product(name: "PersistenceKit", package: "PersistenceKit"),
                .product(name: "PersistenceKitInMemory", package: "PersistenceKit"),
                .product(name: "SubstrateTypes", package: "SubstrateTypes"),
                .product(name: "ConvergenceKit", package: "ConvergenceKit"),
                .product(name: "ConvergenceKitCloudKit", package: "ConvergenceKit"),
                .product(name: "ConvergenceKitCloudKitTestSupport", package: "ConvergenceKit")],
            path: "Tests/GeniusLocusKitSyncTests"
        ),
        .testTarget(
            name: "GeniusLocusKitTests",
            dependencies: [
                "GeniusLocusKit",
                .product(name: "PersistenceKitSchemaMigrations", package: "PersistenceKit"),
                "GeniusLocusKitSchemaMigrations",
                "GeniusLocusKitTestSupport",
                .product(name: "FactExtractionKit", package: "FactExtractionKit"),
                .product(name: "FactExtractionKitProviders", package: "FactExtractionKit"),
                .product(name: "AriaLexiconLib", package: "AriaLexiconLib"),
                // SubstrateKernel: DatasetSignatureTests calls SHA256.hash
                // directly to verify cross-leg preimage hashes without starting
                // a full estate (DatasetSignatureTests+AnchorPreimages.swift).
                .product(name: "SubstrateKernel", package: "SubstrateKernel"),
                .product(name: "SubstrateTypes", package: "SubstrateTypes"),
                .product(name: "LocusKit", package: "LocusKit"),
                // LocusKitEstateFixture: the twenty-row plaintext estate the
                // open-posture tests classify and reopen.
                .product(name: "LocusKitEstateFixture", package: "LocusKit"),
                .product(name: "SynapseKit", package: "SynapseKit"),
                .product(name: "CorpusKit", package: "CorpusKit"),
                .product(name: "CorpusKitWholeRecordDense", package: "CorpusKit"),
                .product(name: "PersistenceKit", package: "PersistenceKit"),
                .product(name: "PersistenceKitInMemory", package: "PersistenceKit"),
                .product(name: "PersistenceKitReplication", package: "PersistenceKit"),
                // PersistenceKitSQLite is required by makeHydrateSQLiteStorage.swift (used by
                // HydrateRoundTripTests.swift and its sibling suites) — the
                // round-trip test flushes to an on-disk SQLite backend and hydrates back
                // into a fresh InMemory instance to verify logical equivalence.
                .product(name: "PersistenceKitSQLite", package: "PersistenceKit"),
                // PersistenceKitPostgreSQL: the live PostgreSQL case in
                // IDLookupBothSpellingsTests.swift (GLK's id lookup against a Rust-spelled
                // node tree; gated on POSTGRES_TEST_URL).
                .product(name: "PersistenceKitPostgreSQL", package: "PersistenceKit"),
                // PersistenceKitTestSupport: faulting Storage/RowStore decorator used
                // by FailClosedPreReadTests to drive the thrown-error branch of the
                // fail-closed pre-read paths in `expunge` and `retireKGFact`.
                .product(name: "PersistenceKitTestSupport", package: "PersistenceKit"),
                .product(name: "QueueKit", package: "QueueKit"),
                .product(name: "SubstrateML", package: "SubstrateML"),
                // IntellectusLib: recall and dense-lane tests (RecallDirectorDegradationTests,
                // DenseLaneStatusTests) install capturing sinks and toggle the enabled flag.
                .product(name: "IntellectusLib", package: "IntellectusLib"),
                // ConvergenceKit: SyncState and the sync types SyncEngineAPITests.swift
                // uses for the syncStateDescription token-vocabulary parity gate.
                .product(name: "ConvergenceKit", package: "ConvergenceKit"),
                .product(name: "ConvergenceKitNone", package: "ConvergenceKit"),
            ],
            path: "Tests/GeniusLocusKitTests",
            swiftSettings: [
                // Mirror the production trait defines into the test target.
                .define("APPLE_ENCODERS", .when(traits: ["AppleEncoders"])),
                .define("MOOTX01_CROSS_ENCODER", .when(traits: ["CrossEncoder"])),
                .define("MOOTX01_DEVELOPER", .when(traits: ["Developer"])),
                .define(
                    "GLK_MIGRATION_FLAT_LAYOUT_TO_CATALOG",
                    .when(traits: ["MigrationFlatLayoutToCatalog"])
                ),
            ]
        ),
        .testTarget(
            name: "GeniusLocusKitMigrationsTests",
            dependencies: [
                "GeniusLocusKit",
                "GeniusLocusKitSchemaMigrations",
                .product(name: "PersistenceKitSchemaMigrations", package: "PersistenceKit"),
                "GeniusLocusKitTestSupport",
                // CorpusKit: the 1.17→1.18 hop tests seed corpus_index_state tombstones.
                .product(name: "CorpusKit", package: "CorpusKit"),
                .product(name: "FactExtractionKit", package: "FactExtractionKit"),
                .product(name: "LocusKit", package: "LocusKit"),
                .product(name: "LocusKitSchemaMigrations", package: "LocusKit"),
                .product(name: "PersistenceKit", package: "PersistenceKit"),
                .product(name: "PersistenceKitInMemory", package: "PersistenceKit"),
                .product(name: "PersistenceKitSQLite", package: "PersistenceKit"),
                // PersistenceKitTestSupport: the WriteHold decorator that holds the
                // 1.13→1.14 marker block open.
                .product(name: "PersistenceKitTestSupport", package: "PersistenceKit"),
                // SQLCipher: test fixtures use the raw C API (sqlite3_file_control) to
                // inject reserve=12 geometry before the first page write — the only way
                // to set the reserve without an engine-path round-trip. Legitimate in
                // tests only; production code never spawns raw connections to estate files.
                .product(name: "SQLCipher", package: "SQLCipher"),
            ],
            path: "Tests/GeniusLocusKitMigrationsTests",
            swiftSettings: [
                .define("GLK_MIGRATION_FLAT_LAYOUT_TO_CATALOG", .when(traits: ["MigrationFlatLayoutToCatalog"])),
                .define("GLK_MIGRATION_V1_0_TO_V1_1", .when(traits: ["MigrationV1_0ToV1_1"]))
            ]
        ),
        // Tests for the GLK 1.4 -> 1.5 storage-ledger kit-id capsule.
        // Verifies that a v1_4-stamped estate carrying the SynapseKit ledger
        // rows ends with SynapseKit rows at the same versions and a v1_5
        // stamp, that a second run is a no-op, that an estate without the
        // rows is stamped without change, and that the chain from v1_0 ends
        // at v1_5.
        .testTarget(
            name: "GLKMigrationV1_4ToV1_5Tests",
            dependencies: [
                "GeniusLocusKitTestSupport",
                "GeniusLocusKit",
                "GeniusLocusKitSchemaMigrations",
                .product(name: "PersistenceKitSchemaMigrations", package: "PersistenceKit"),
                .product(name: "LocusKit", package: "LocusKit"),
                .product(name: "PersistenceKit", package: "PersistenceKit"),
                .product(name: "PersistenceKitInMemory", package: "PersistenceKit"),
                .product(name: "PersistenceKitSQLite", package: "PersistenceKit"),
                .product(name: "SynapseKit", package: "SynapseKit"),
            ],
            path: "Tests/GLKMigrationV1_4ToV1_5Tests",
            swiftSettings: [
                .define(
                    "GLK_MIGRATION_V1_4_TO_V1_5",
                    .when(traits: ["MigrationV1_4ToV1_5"])
                ),
                .define(
                    "GLK_MIGRATION_V1_0_TO_V1_1",
                    .when(traits: ["MigrationV1_0ToV1_1"])
                ),
            ]
        ),
        // Tests for the GLK 1.5 -> 1.6 column-drop capsule. Verifies that a
        // v1_5-stamped estate carrying corpus_index_state.composition_policy
        // (with or without a CorpusKitIndexState ledger row) ends without the
        // column, its checkpoint rows intact, and a v1_6 stamp; that a second
        // run is a no-op; that a fresh estate is stamped without the capsule;
        // and that the chain from v1_4 ends at v1_6.
        .testTarget(
            name: "GLKMigrationV1_5ToV1_6Tests",
            dependencies: [
                "GeniusLocusKitTestSupport",
                "GeniusLocusKit",
                "GeniusLocusKitSchemaMigrations",
                .product(name: "PersistenceKitSchemaMigrations", package: "PersistenceKit"),
                .product(name: "CorpusKit", package: "CorpusKit"),
                .product(name: "LocusKit", package: "LocusKit"),
                .product(name: "PersistenceKit", package: "PersistenceKit"),
                .product(name: "PersistenceKitInMemory", package: "PersistenceKit"),
                .product(name: "PersistenceKitSQLite", package: "PersistenceKit"),
            ],
            path: "Tests/GLKMigrationV1_5ToV1_6Tests",
            swiftSettings: [
                .define(
                    "GLK_MIGRATION_V1_5_TO_V1_6",
                    .when(traits: ["MigrationV1_5ToV1_6"])
                ),
                .define(
                    "GLK_MIGRATION_V1_4_TO_V1_5",
                    .when(traits: ["MigrationV1_4ToV1_5"])
                ),
                .define(
                    "GLK_MIGRATION_V1_6_TO_V1_7",
                    .when(traits: ["MigrationV1_6ToV1_7"])
                ),
            ]
        ),
        // Tests for the GLK 1.6 -> 1.7 whole-record float vacuum capsule. A
        // v1_6-stamped estate carrying binary, float and span rows and an
        // hnsw_graph row ends with the float and graph rows gone, the binary
        // and span rows intact, the sidecar loading without a rebuild, the
        // same ordered binary neighbours, the float representation claim
        // released and a v1_7 stamp; a second run is a no-op; the chain from
        // v1_5 ends at v1_7; an audition estate keeps its rows.
        .testTarget(
            name: "GLKMigrationV1_6ToV1_7Tests",
            dependencies: [
                "GeniusLocusKitTestSupport",
                "GeniusLocusKit",
                "GeniusLocusKitSchemaMigrations",
                .product(name: "PersistenceKitSchemaMigrations", package: "PersistenceKit"),
                .product(name: "CorpusKit", package: "CorpusKit"),
                .product(name: "LocusKit", package: "LocusKit"),
                .product(name: "PersistenceKit", package: "PersistenceKit"),
                .product(name: "PersistenceKitInMemory", package: "PersistenceKit"),
                .product(name: "PersistenceKitSQLite", package: "PersistenceKit"),
                .product(name: "SynapseKit", package: "SynapseKit"),
            ],
            path: "Tests/GLKMigrationV1_6ToV1_7Tests",
            swiftSettings: [
                .define(
                    "GLK_MIGRATION_V1_6_TO_V1_7",
                    .when(traits: ["MigrationV1_6ToV1_7"])
                ),
                .define(
                    "GLK_MIGRATION_V1_5_TO_V1_6",
                    .when(traits: ["MigrationV1_5ToV1_6"])
                ),
                .define("MOOTX01_CROSS_ENCODER", .when(traits: ["CrossEncoder"])),
            ]
        ),
        // Tests for the 1.7 -> 1.8 capsule: absent-means-on seeding, idempotent
        // stamp, explicit-off preserved, v1_8 stamped, chain integration.
        .testTarget(
            name: "GLKMigrationV1_7ToV1_8Tests",
            dependencies: [
                "GeniusLocusKitTestSupport",
                "GeniusLocusKit",
                "GeniusLocusKitSchemaMigrations",
                .product(name: "PersistenceKitSchemaMigrations", package: "PersistenceKit"),
                .product(name: "PersistenceKit", package: "PersistenceKit"),
                .product(name: "PersistenceKitInMemory", package: "PersistenceKit"),
                .product(name: "PersistenceKitSQLite", package: "PersistenceKit"),
            ],
            path: "Tests/GLKMigrationV1_7ToV1_8Tests",
            swiftSettings: [
                .define(
                    "GLK_MIGRATION_V1_7_TO_V1_8",
                    .when(traits: ["MigrationV1_7ToV1_8"])
                ),
            ]
        ),
        // Tests for the 1.8 -> 1.9 capsule: the five preferences seeded, the
        // recall_ratings table created, explicit-off preserved, v1_9 stamped,
        // chain integration from v1_8.
        .testTarget(
            name: "GLKMigrationV1_8ToV1_9Tests",
            dependencies: [
                "GeniusLocusKitTestSupport",
                "GeniusLocusKit",
                "GeniusLocusKitSchemaMigrations",
                .product(name: "PersistenceKitSchemaMigrations", package: "PersistenceKit"),
                .product(name: "PersistenceKit", package: "PersistenceKit"),
                .product(name: "PersistenceKitInMemory", package: "PersistenceKit"),
                .product(name: "PersistenceKitSQLite", package: "PersistenceKit"),
            ],
            path: "Tests/GLKMigrationV1_8ToV1_9Tests",
            swiftSettings: [
                .define(
                    "GLK_MIGRATION_V1_8_TO_V1_9",
                    .when(traits: ["MigrationV1_8ToV1_9"])
                ),
            ]
        ),
        .testTarget(
            name: "GLKMigrationV1_9ToV1_10Tests",
            dependencies: [
                "GeniusLocusKit",
                "GeniusLocusKitSchemaMigrations",
                .product(name: "PersistenceKitSchemaMigrations", package: "PersistenceKit"),
                .product(name: "PersistenceKit", package: "PersistenceKit"),
                .product(name: "PersistenceKitSQLite", package: "PersistenceKit"),
                .product(name: "LocusKit", package: "LocusKit")
            ],
            swiftSettings: [.define("GLK_MIGRATION_V1_9_TO_V1_10", .when(traits: ["MigrationV1_9ToV1_10"]))]
        ),
        // Tests for the app-container -> catalog-layout capsule over temporary
        // directories: no-op, full move with rename, partial move, refusal,
        // other records left alone, resume, key hook order, emptied legacy
        // folder removed.
        .testTarget(
            name: "GLKMigrationAppContainerToCatalogTests",
            dependencies: [
                "GeniusLocusKit",
                "GeniusLocusKitSchemaMigrations",
                .product(name: "PersistenceKitSchemaMigrations", package: "PersistenceKit"),
            ],
            path: "Tests/GLKMigrationAppContainerToCatalogTests",
            swiftSettings: [
                .define(
                    "GLK_MIGRATION_APP_CONTAINER_TO_CATALOG",
                    .when(traits: ["MigrationAppContainerToCatalog"])
                ),
            ]
        ),
    ]
)

// Group targets are absent from unit builds, rather than merely skipped at execution.
if ProcessInfo.processInfo.environment["GROUP"] == "integration" {
    package.targets.append(.testTarget(
        name: "GLKMigrationV1_0ToV1_1Tests",
        dependencies: [
            "GeniusLocusKitTestSupport",
            "GeniusLocusKit",
            "GeniusLocusKitSchemaMigrations",
            .product(name: "QueueKit", package: "QueueKit"),
            .product(name: "PersistenceKitSchemaMigrations", package: "PersistenceKit"),
            .product(name: "CorpusKit", package: "CorpusKit"),
            .product(name: "CorpusKitProviders", package: "CorpusKit"),
            .product(name: "CorpusKitWholeRecordDense", package: "CorpusKit"),
            .product(name: "LocusKit", package: "LocusKit"),
            .product(name: "PersistenceKit", package: "PersistenceKit"),
            .product(name: "PersistenceKitInMemory", package: "PersistenceKit"),
            .product(name: "PersistenceKitSQLite", package: "PersistenceKit"),
            .product(name: "SynapseKit", package: "SynapseKit"),
        ],
        path: "Tests/Integration/GLKMigrationV1_0ToV1_1Tests",
        swiftSettings: [
            .define(
                "GLK_MIGRATION_V1_0_TO_V1_1",
                .when(traits: ["MigrationV1_0ToV1_1"])
            ),
            .define("MOOTX01_CROSS_ENCODER", .when(traits: ["CrossEncoder"])),
        ]
    ))
    package.targets.append(.testTarget(
        name: "GeniusLocusKitIntegrationTests",
        dependencies: [
            "GeniusLocusKit",
            "GeniusLocusKitSchemaMigrations",
            .product(name: "PersistenceKitSchemaMigrations", package: "PersistenceKit"),
            "GeniusLocusKitTestSupport",
            .product(name: "ConvergenceKit", package: "ConvergenceKit"),
            // P14DerivationSyncTests: two kits through real CloudKit sync engines.
            .product(name: "ConvergenceKitCloudKit", package: "ConvergenceKit"),
            .product(name: "ConvergenceKitCloudKitTestSupport", package: "ConvergenceKit"),
            .product(name: "ConvergenceKitFederation", package: "ConvergenceKit"),
            .product(name: "FactExtractionKit", package: "FactExtractionKit"),
            // FactExtractionDutyTests: the real fact-extraction duty with the bundled extractor providers.
            .product(name: "FactExtractionKitProviders", package: "FactExtractionKit"),
            // IntellectusLib: the telemetry suites (GeniusLocusKitTelemetryTests), DegradationCounterGateTests
            // and OpenCloseWindowTests install sinks and toggle the monitoring flag.
            .product(name: "IntellectusLib", package: "IntellectusLib"),
            .product(name: "LatticeLib", package: "LatticeLib"),
            .product(name: "LocusKit", package: "LocusKit"),
            .product(name: "ModelRuntimeKit", package: "ModelRuntimeKit"),
            .product(name: "PersistenceKit", package: "PersistenceKit"),
            .product(name: "PersistenceKitInMemory", package: "PersistenceKit"),
            // Real tableless-file fixtures use the routed SQLite open and its C declarations.
            .product(name: "PersistenceKitSQLite", package: "PersistenceKit"),
            .product(name: "SQLCipher", package: "SQLCipher"),
            .product(name: "SubstrateML", package: "SubstrateML"),
            .product(name: "SubstrateTypes", package: "SubstrateTypes"),
            .product(name: "QueueKit", package: "QueueKit"),
            .product(name: "SynapseKit", package: "SynapseKit"),
            .product(name: "CorpusKit", package: "CorpusKit"),
            .product(name: "CorpusKitProviders", package: "CorpusKit"),
            .product(name: "CorpusKitWholeRecordDense", package: "CorpusKit"),
        ],
        path: "Tests/Integration/GeniusLocusKitIntegrationTests",
        swiftSettings: [
            .define("GLK_MIGRATION_FLAT_LAYOUT_TO_CATALOG", .when(traits: ["MigrationFlatLayoutToCatalog"])),
            // The signal-log tests (RecallSignalLogTests, RecallHybridShapeTests+SignalLog)
            // are `#if MOOTX01_DEVELOPER` and compile to nothing without it.
            .define("MOOTX01_DEVELOPER", .when(traits: ["Developer"])),
        ]
    ))
}
// Tests/Validation/ selects the validation group (scripts/moot-test): here, the live
// on-device model tests and the finisher's sampled WAL peak. A unit or integration
// run never declares or compiles this target.
if ProcessInfo.processInfo.environment["GROUP"] == "validation" {
    package.targets.append(.testTarget(
        name: "GeniusLocusKitValidationTests",
        dependencies: [
            "GeniusLocusKit",
            "GeniusLocusKitTestSupport",
            .product(name: "LocusKit", package: "LocusKit"),
            .product(name: "PersistenceKit", package: "PersistenceKit"),
            .product(name: "PersistenceKitInMemory", package: "PersistenceKit"),
        ],
        path: "Tests/Validation/GeniusLocusKitValidationTests"
    ))
}
