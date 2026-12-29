// swift-tools-version: 6.2
//
// NeuronKit is the algorithms layer of the MOOTx01 substrate. It hosts
// the dreaming and maintenance daemons, SolverBandit, and AutonomicGovernor;
// on-demand reasoning functions (hybrid recall, MMR diversification, context
// synthesis, branch operations, tournament scoring, and Bradley-Terry);
// and reasoning lenses over upstream math primitives. See NEURONKIT_SPEC.md.
//
// Lattice-anchor inference wraps EideticLib's text-to-anchor lookup in a
// substrate-shaped LatticeAnchorInference result, including confidence,
// enrichment-status bits, and pipeline mode. The result describes the
// inference; it does not write provenance or audit records.
//
// Per DESIGN_CONSTRAINTS.md C-1, this kit takes no external ML runtime
// dependencies. Its package dependencies are in-repository libraries and kits.

import PackageDescription
import Foundation

let package = Package(
    name: "NeuronKit",
    platforms: [
        // Aligned with GeniusLocusKit so the estate-handle dependency
        // resolves cleanly.
        .macOS("27.0"),
        .iOS("27.0"),
    ],
    products: [
        .library(
            name: "NeuronKit",
            targets: ["NeuronKit"]
        ),
    ],
    traits: [],
    dependencies: [
        .package(path: "../../libs/EideticLib"),
        // LatticeLib supplies Tokenizer.tokenize (UAX #29 word boundaries) and
        // LatticeLib.wordClass(_:tagger:recordNovel:) with .hmm and recordNovel:false,
        // the deterministic HMM/Viterbi novel-token tagger. The recordNovel:false
        // flag suppresses pool accumulation so memory-drawer content is not
        // leaked to the pool pipeline. HMMFeatureExtractor
        // (Lenses/HMMFeatureExtractor.swift) depends on both.
        .package(path: "../../libs/LatticeLib"),
        // IntellectusLib is the zero-dependency telemetry leaf.
        // NeuronKit emits self-report metrics at hybrid recall, dreaming
        // cycle, and Bradley-Terry boundaries.
        // When monitoring is off (the default), every Intellectus.report(...)
        // call is a single atomic load + branch — zero allocation, no clock.
        // IntellectusLib depends on nothing, so the layering is safe.
        .package(path: "../../libs/IntellectusLib"),
        // GeniusLocusKit resolves `EstateHandle` and the nine estate
        // verbs (notably `recall`). All substrate writes flow through
        // this surface; NeuronKit calls no write API on LocusKit,
        // SynapseKit, CorpusKit, or PersistenceKit (B-1 invariant). LocusKit
        // is also a direct dependency because the substrate's `Drawer`
        // value type and its read-only adjective-state extensions
        // (notably `isCurrentlyBelieved`) are used to shape the
        // reasoning surface's value types and synthesis math. The
        // read-only value-type access is the B-1 exception; no LocusKit verb
        // call, no SQL, no storage handle is touched from NeuronKit.
        .package(path: "../GeniusLocusKit"),
        .package(path: "../LocusKit"),
        // EngramLib supplies the typed `Engram` (Fingerprint256) and
        // its `distance(_:_:)` Hamming primitive. NEURONKIT_SPEC § 5, B-1
        // permits this typed-math dependency; standalone `mmrRank`
        // (MMRRank.swift) computes relevance and inter-candidate similarity
        // from that distance.
        // This is a typed-math dependency only — no substrate, SQL, or
        // estate-verb access — so it is consistent with the B-1
        // invariant that bars direct LocusKit/SynapseKit/CorpusKit calls.
        .package(path: "../../libs/EngramLib"),
        .package(path: "../../libs/SubstrateTypes"),
        // SubstrateML supplies the gated reasoning-lens math primitives
        // (EigenvalueCentrality, CommunityDetection, RandomWalks, and the
        // topic/preference/prediction primitives). The reasoning lenses
        // (Sources/NeuronKit/Lenses/) are pure shapes over these primitives
        // and own no math (SPEC I-17); this is a typed-math dependency only,
        // consistent with B-1.
        .package(path: "../../libs/SubstrateML"),
        // ContextDistillLib supplies ReferenceExpansionLimits, the caller-supplied
        // bounds that distillCluster(renderLimits:) takes and forwards to
        // SubstrateML's DistillationPipeline.run. SubstrateML does not re-export the
        // type, so NeuronKit names it through a direct dependency, as it does for
        // LatticeLib. ContextDistillLib is foundation tier (MootProductIdentity only);
        // no inversion.
        .package(path: "../../libs/ContextDistillLib"),
        // PersistenceKit is a test-only dependency used by the integration test
        // target's in-memory and SQLite estate fixtures. No NeuronKit production source
        // touches PersistenceKit; the B-1 invariant is preserved.
        .package(path: "../PersistenceKit"),
        // QueueKit is a test-only dependency. The K-327 GC-sweep test opens the
        // estate's queue.sqlite sibling to plant and inspect a signals row, using the
        // same sibling derivation the standing-signal scheduler uses. No NeuronKit
        // production source imports QueueKit; the B-1 invariant is preserved.
        .package(path: "../QueueKit"),
    ],
    targets: [
        .target(
            name: "NeuronKit",
            dependencies: [
                .product(name: "EideticLib", package: "EideticLib"),
                // Tokenizer + HMM wordClass tagger for the production feature extractor
                // (HMMFeatureExtractor.swift). Direct dep required: NeuronKit calls
                // LatticeLib symbols directly; transitive access via EideticLib is not
                // stable. Citation: in-repository dependency direction.
                .product(name: "LatticeLib", package: "LatticeLib"),
                .product(name: "IntellectusLib", package: "IntellectusLib"),
                .product(name: "GeniusLocusKit", package: "GeniusLocusKit"),
                .product(name: "LocusKit", package: "LocusKit"),
                .product(name: "EngramLib", package: "EngramLib"),
                .product(name: "SubstrateTypes", package: "SubstrateTypes"),
                // Gated lens math (SPEC I-17).
                .product(name: "SubstrateML", package: "SubstrateML"),
                // ReferenceExpansionLimits, the render-limits parameter of distillCluster.
                .product(name: "ContextDistillLib", package: "ContextDistillLib"),
            ],
            swiftSettings: [
            ]
        ),
        .testTarget(
            name: "NeuronKitTests",
            dependencies: [
                "NeuronKit",
                .product(name: "SubstrateTypes", package: "SubstrateTypes"),
                // LensVectorConformanceTests uses RowLite and temporal causality types.
                .product(name: "SubstrateML", package: "SubstrateML"),
                // Lens tests pass explicit ReferenceExpansionLimits to distillCluster
                // and DistillationPipeline.run; the test files import ContextDistillLib.
                .product(name: "ContextDistillLib", package: "ContextDistillLib"),
                // PreferenceLensTests constructs RecallTraceItem values directly
                // for the 1,000-trace window conformance vector (PREF-1).
                .product(name: "LocusKit", package: "LocusKit"),
            ],
            // Shared conformance fixtures: lens_vectors.json and
            // reduction_vectors.json are read by both the Swift and Rust tests.
            resources: [.copy("Fixtures")],
            swiftSettings: [
            ]
        ),
    ]
)

// Declare the real-estate integration fixtures only for their group, so unit
// builds neither compile them nor acquire their substrate-only dependencies.
if ProcessInfo.processInfo.environment["GROUP"] == "integration" {
    package.targets.append(.testTarget(
        name: "NeuronKitIntegrationTests",
        dependencies: [
            "NeuronKit",
            .product(name: "IntellectusLib", package: "IntellectusLib"),
            .product(name: "GeniusLocusKit", package: "GeniusLocusKit"),
            .product(name: "LocusKit", package: "LocusKit"),
            .product(name: "PersistenceKit", package: "PersistenceKit"),
            .product(name: "PersistenceKitInMemory", package: "PersistenceKit"),
            .product(name: "SubstrateTypes", package: "SubstrateTypes"),
            .product(name: "PersistenceKitSQLite", package: "PersistenceKit"),
            .product(name: "QueueKit", package: "QueueKit"),
        ],
        path: "Tests/Integration/NeuronKitIntegrationTests"
    ))
}
