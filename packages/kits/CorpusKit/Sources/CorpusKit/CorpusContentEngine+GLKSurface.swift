// CorpusContentEngine+GLKSurface.swift
// The GLK orchestration surface.
import EngramLib
import Foundation
import MootProductIdentity
import IntellectusLib
import OSLog
import PersistenceKit
import PersistenceKitSQLite
import QueueKit
import SubstrateTypes
import SynapseKit
import Synchronization

extension CorpusContentEngine {
    // MARK: - GLK orchestration surface

    /// BM25-only top-k with the RecallDirector's historical tuple labels.
    /// Identity is DIRECT: the returned `sourceID` IS the canonical content
    /// ID (Drawer ID) — no translation happened to produce it.
    public func bm25TopKBySource(
        query: String, limit: Int
    ) async throws -> [(sourceID: String, score: Float)] {
        try await bm25TopK(query: query, limit: limit)
            .map { (sourceID: $0.id, score: $0.score) }
    }

    /// `bm25TopKBySource` restricted to the sources in `within` (scope-first
    /// lexical read).
    public func bm25TopKBySource(
        query: String, limit: Int, within: Set<String>
    ) async throws -> [(sourceID: String, score: Float)] {
        try await bm25TopK(query: query, limit: limit, within: within)
            .map { (sourceID: $0.id, score: $0.score) }
    }

    /// Live indexed content IDs as a Set — the intake backfill's skip set.
    public func indexedSourceIDs() async throws -> Set<String> {
        Set(try await indexedContentIDs())
    }

    /// The members of `candidates` that are live indexed content. Same
    /// membership as `indexedSourceIDs()` restricted to `candidates`, read by
    /// content ID (chunked indexed `IN` statements), so a caller that owns a
    /// small ID set pays for that set and not for the whole index.
    public func indexedSourceIDs(among candidates: Set<String>) async throws -> Set<String> {
        try await indexState.activeIndexedContentIDs(among: candidates)
    }

    /// Per-content derived-index coverage attestations: which canonical
    /// (revision, digest) each ID's derived rows currently reflect. This is
    /// the engine's ONLY integrity surface — canonical-content integrity is
    /// the LocusKit Drawer content root; the engine attests coverage and
    /// never builds a second content Merkle hierarchy.
    public func indexCoverageAttestations() async throws
        -> [(contentID: CorpusContentID, revision: Int64, digest: String)] {
        try await indexState.allStates()
            .filter { $0.contentID != Self.feedCursorRowID }
            .map { ($0.contentID, $0.revision, $0.digest) }
    }

    /// All non-cursor index-state rows for this corpus engine, without
    /// filtering by content ID.
    ///
    /// A state probe: no production code calls it. The tests of this kit and of
    /// GeniusLocusKit read it to see which content IDs are indexed and what each
    /// row records. The feed-cursor sentinel row is excluded (same filter as
    /// `indexCoverageAttestations`).
    public func allIndexStates() async throws -> [CorpusIndexState] {
        try await indexState.allStates()
            .filter { $0.contentID != Self.feedCursorRowID }
    }

    /// Indexed content-row count (content-unit semantics — canonical rows,
    /// not chunks). The estate drain status reports this.
    public func count() async throws -> Int {
        try await indexState.activeIndexedCount()
    }

    /// The estate's single dense vector store, borrowed by the composition
    /// layer for its scored-recall vector lane (one store, one resident
    /// array).
    public var sharedVectorStore: VectorStore { vectorStore }

    /// Clear one content ID's derived state directly (the expunge/withdraw
    /// verb path — removal authority is the GLK/LocusKit verb; this clears
    /// the derived rows it owns).
    ///
    /// `now` is the caller's clock. It is stamped into the removed content's
    /// tombstone `updatedAt` through `clearDerivedState` and `softRemove`; the
    /// removal path reads no engine clock.
    public func removeContent(id: CorpusContentID, now: Date) async throws {
        try validate(id: id)
        try await clearDerivedState(id: id, now: now)
    }

    /// The declared encode speed. The content drain runs serially per job, so
    /// this setting has no effect. It is accepted to keep the estate governor's surface.
    public func setEncodeSpeed(_ speed: EncodeSpeed) {
        // Intentionally empty: the drain is serial per job.
    }

    /// Destroy this engine's recall index, scoped to what this engine owns:
    ///   - BM25 estate tables, checkpoints, and basis/counts are corpus-exclusive
    ///     tables and are cleared wholesale, except the tombstones that still owe a
    ///     release-sweep delete: their checkpoints stay so recall keeps filtering them;
    ///   - vector rows are deleted by EXACT KEY (every checkpointed content
    ///     ID × slot model × lane) — rows of other lanes are never touched;
    ///   - the engine's consumer claims are released; representations still
    ///     claimed by other lanes survive untouched.
    public func destroyRecallIndex() async throws {
        // Claim-aware (see `derivedVectorKeys`): keys in representation families
        // another retained consumer also claims are NOT deleted — that claimant
        // may own the exact same rows. The engine releases its own claims below;
        // the surviving claimant's rows survive with it.
        var derivedKeys: [String] = []
        for id in try await indexedContentIDs() {
            derivedKeys.append(contentsOf: try await unitKeys(for: id).sorted())
        }
        let shared = try await sharedRepresentationFamilies()
        let keys = derivedVectorKeys(unitKeys: derivedKeys, shared: shared)
        try await vectorStore.deleteVectors(keys: keys)
        try await invertedIndex.deleteAll()
        // Tombstones that still owe a release-sweep delete keep their rows, so recall keeps
        // filtering them; every live checkpoint goes.
        try await indexState.clearAllExceptRetainedTombstones()
        try await coverageStore.clearAll()
        try await basisStore.deleteAll()
        try await countsStore.deleteAll()
        try await claims.releaseAllClaims(consumer: Self.claimsConsumer)
    }
}
