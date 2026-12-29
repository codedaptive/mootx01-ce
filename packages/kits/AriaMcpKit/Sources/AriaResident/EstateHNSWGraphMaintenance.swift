// EstateHNSWGraphMaintenance.swift
//
// Production adapter for NeuronKit's `HNSWGraphMaintenance` seam.
//
// ── Why this lives in AriaResident and not in NeuronKit ──────────────────
// The seam protocol is declared in NeuronKit
// (Dreaming/HNSWGraphMaintenance.swift) and is pure: every method takes a
// `Date` and returns nothing, so the protocol carries no SynapseKit type.
// That purity is the whole point of the seam.
//
// The ADAPTER is the half that must hold a real `VectorStore`, so it
// belongs on the app side of the boundary.
//
// Declaring it inside NeuronKit would force `import SynapseKit` into that
// package and put a live storage handle on the wrong side of B-1.
// NeuronKit's B-1 (NEURONKIT_SPEC.md § 5) allows typed-math and lookup
// dependencies with no substrate access (EngramLib, EideticLib, SubstrateML)
// and one acknowledged exception, read-only LocusKit value types. This
// adapter holds a `VectorStore` and calls two of its write methods, which
// B-1 does not allow inside NeuronKit, so it lives here.

import Foundation
import NeuronKit
import SynapseKit

/// Production `HNSWGraphMaintenance` that delegates to a `VectorStore`'s
/// public HNSW maintenance surface.
///
/// Holds a direct reference to the `VectorStore` that owns the float lane
/// for the estate. `DreamingDaemon` never touches `VectorStore` directly;
/// this adapter is the seam between them, and it lives at the app layer
/// because it is the half that holds storage.
///
/// Construction: `EstateHost` creates an instance with the estate's
/// `VectorStore` (`EstateHost+Launch.swift:126`) and passes it to
/// `AutonomicGovernor(hnswMaintenance:)`.
public struct EstateHNSWGraphMaintenance: HNSWGraphMaintenance {

    private let vectorStore: VectorStore

    /// Construct a maintenance adapter for the given estate's vector store.
    ///
    /// - Parameter vectorStore: The `VectorStore` whose HNSW graphs this
    ///   adapter maintains. Must be the same instance used by the estate's
    ///   recall pipeline.
    public init(vectorStore: VectorStore) {
        self.vectorStore = vectorStore
    }

    // The seam has no graph-rebuild method: a retrain's publish goes through
    // CorpusKit, and the post-publish `rebuildHNSWIndex(for:)` per trainable
    // model builds the graph. VectorStore.publishShadowGeneration flips the
    // serving generation in one transaction, then rebuilds the graph after the
    // flip commits, in up to three attempts; if all abandon, no graph is
    // persisted until a later rebuildHNSWIndex(for:) or the model's next swap.

    /// Delegates to `VectorStore.compactAllHNSWTombstones()`.
    public func compactFloatIndexTombstones(now: Date) async throws {
        try await vectorStore.compactAllHNSWTombstones()
    }

    /// Delegates to `VectorStore.reclaimSupersededGenerations()`.
    ///
    /// A publish leaves the superseded generation's rows pending-reclaim,
    /// and BETA reclaims them. The
    /// underlying call returns a per-modelID count; the seam is void, so the
    /// count is dropped here. Reclamation is idempotent and resumable, so a
    /// partial pass is safe to repeat on the next BETA cycle.
    ///
    /// The protocol provides no default implementation on purpose: an
    /// unwired conformer must be a compile error, because a silent no-op
    /// would make "reclamation never wired" indistinguishable from
    /// "reclamation works".
    public func reclaimSupersededGenerations(now: Date) async throws {
        _ = try await vectorStore.reclaimSupersededGenerations()
    }
}
