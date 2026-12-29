// BasisStore.swift
//
// Persistence for a trained embedding provider's serialized basis blob. The "trained brain" of a distributional provider
// (RI/LSA) is a versioned byte blob produced by the basis codec
// via `TrainableEmbeddingBasis.serializeBasis()`. This store persists that
// blob so the dense lane is trained-ready immediately after a process
// restart, without re-running training on every open.
//
// Layering: this store lives in CorpusKit core and depends only on
// PersistenceKit + SubstrateTypes, exactly like BundleStore. It never
// imports CorpusKitProviders — the blob bytes are opaque here; only the
// trainable provider (reached through the TrainableEmbeddingBasis seam)
// interprets them.
//
// ## Format-version gate (not here)
//
//   The store returns whatever bytes are persisted. Whether those bytes are
//   a CURRENT basis is decided by the open path: `Corpus.resolveProvider`
//   compares the persisted blob's five-byte frame (`BasisBlobFrame`) with
//   the frame the fresh provider writes and serves the slot untrained on a
//   version mismatch; `CorpusProviderCountsStore.restoreCounts(into:)` does
//   the same for counts rows. A retrain then UPSERTs a current blob here.

import Foundation
import PersistenceKit
import SubstrateTypes

// ─────────────────────────────────────────────────────────────────
// DO NOT REIMPLEMENT SUBSTRATE MATH.
//
// The substrate publishes conformance-gated primitives listed in
// docs/engineering/HARNESS_REFERENCE.md. The basis blob is produced
// by the basis codec via the TrainableEmbeddingBasis seam; this store
// only persists and returns the opaque bytes. It computes nothing.
// ─────────────────────────────────────────────────────────────────

/// Storage for a trained embedding provider's serialized basis blob.
///
/// Blobs are split into parts of at most `chunkByteLimit` bytes to avoid
/// SQLite's `SQLITE_LIMIT_LENGTH` ceiling (~1 GB per bound value). Each part
/// is one row; `load` reassembles them in `part_index` order.
///
/// One logical basis per (modelID, modelVersion). `upsert` writes/replaces
/// all parts and the metadata row; `load` reads the parts back reassembled;
/// `deleteAll` wipes every basis part and metadata row as part of
/// `Corpus.destroyRecallIndex()`. The store interprets none of the bytes: only
/// the trainable provider does, via the TrainableEmbeddingBasis seam.
public actor BasisStore {

    /// Maximum bytes per storage part. 256 MB keeps each SQLite bind well
    /// below the 1 GB SQLITE_LIMIT_LENGTH ceiling even after WAL overhead.
    /// Overridden at init for test seaming (pass a small value to exercise
    /// the multi-part path without allocating a real 256 MB blob).
    public static let chunkSizeLimit: Int = 256 * 1024 * 1024

    let storage: any Storage
    /// Per-instance chunk ceiling. Defaults to `chunkSizeLimit`; tests pass a
    /// small value (e.g. 64 bytes) to exercise multi-part paths cheaply.
    let chunkByteLimit: Int

    /// Create a BasisStore backed by `storage`.
    ///
    /// - Parameters:
    ///   - storage: the PersistenceKit storage backend.
    ///   - chunkByteLimit: maximum bytes per storage part. Defaults to
    ///     `BasisStore.chunkSizeLimit` (256 MB). Pass a smaller value in
    ///     tests to exercise the multi-part path without a large allocation.
    public init(storage: any Storage, chunkByteLimit: Int = BasisStore.chunkSizeLimit) {
        self.storage = storage
        self.chunkByteLimit = chunkByteLimit
    }

    /// Delete every basis part row and every basis metadata row. Used by
    /// `Corpus.destroyRecallIndex()` so a destroyed corpus leaves no trained
    /// basis behind.
    public func deleteAll() async throws {
        try await deleteAll(into: storage.rowStore)
    }

    func deleteAll(into rowStore: any RowStore) async throws {
        _ = try await rowStore.delete(table: "corpus_provider_basis_meta", where: .isTrue)
        _ = try await rowStore.delete(
            table: "corpus_provider_basis",
            where: .isTrue
        )
    }
}
