// BundleStore.swift
//
// Storage for RAG chunks (the "content half" of a content-plus-
// vector bundle). The vector half lives in SynapseKit's vectors
// table; the bundle store maintains the chunks table and the
// join via (chunk.id.uuidString == vector.item_id) by convention
// (arch spec §4.1).
//
// Chunks are content-addressed and immutable, so duplicate inserts are no-ops. The
// table is not declared appendOnly (appendOnly: false) because scrubText zeroes
// verbatim text and clears content_hash on expunge. Row-level removal is not a
// BundleStore operation; chunk content is erased through scrubText.

import Foundation
import IntellectusLib
import SubstrateTypes
import SubstrateLib
import SubstrateKernel
import PersistenceKit
// ─────────────────────────────────────────────────────────────────
// DO NOT REIMPLEMENT SUBSTRATE MATH.
//
// The substrate publishes conformance-gated primitives listed in
// docs/engineering/HARNESS_REFERENCE.md. If you
// need SimHash, Hamming, OR-reduce, Fingerprint256 ops, HammingNN
// top-K, HLC, AuditGate, MatrixDecay, AuditLogFold, Bradley-Terry,
// NMF, FFT, eigenvalue centrality, or any other substrate primitive,
// it's already in SubstrateTypes / SubstrateKernel / SubstrateML.
// CI catches drift four ways.
// ─────────────────────────────────────────────────────────────────

public actor BundleStore {

    let storage: any Storage

    /// The hashing decorator wrapping the raw row store. Intercepts
    /// inserts to hashable tables, computes ContentHash via
    /// MerkleHash.leaf, and emits DirtyChainEvents for Merkle rollup.
    internal let hashingRowStore: HashingRowStore

    /// The decorator's configuration and dirty-chain sink, kept so `insert`
    /// can put the same decorator over a transaction block's row store
    /// (PERSISTENCEKIT_SPEC B-2a).
    internal let hashConfig: HashOnWriteConfig
    internal let dirtyChainSink: HashingRowStore.ObserverRegistryRef?

    /// Pre-insert cache for the HashParentChainProvider callback.
    internal let parentChainCache = ParentChainCache()

    /// The total order of every time-ordered chunk read: (physical time, logical
    /// count, node, then id). The id makes the order total, so a paged read cannot
    /// repeat or skip a chunk whose stamps tie. Matches `idx_chunks_hlc`.
    static let hlcOrder: [OrderClause] = ["physical_time", "logical_count", "node_id", "id"].map {
        OrderClause(column: Column(table: "chunks", name: $0), direction: .ascending)
    }

    /// Designated initialiser.
    ///
    /// Wraps the storage's raw row store in a `HashingRowStore` that
    /// computes ContentHash via `MerkleHash.leaf` on every chunk insert.
    /// The `dirtyChainSink` parameter accepts DirtyChainEvents for
    /// downstream Merkle rollup consumers.
    public init(
        storage: any Storage,
        dirtyChainSink: HashingRowStore.ObserverRegistryRef? = nil
    ) {
        self.storage = storage

        let cache = parentChainCache
        let hashableTables: Set<String> = ["chunks"]

        let config = HashOnWriteConfig(
            hashableTables: hashableTables,
            hashProvider: { table, rowKey, values -> ContentHash in
                // Extract the chunk text for hashing. The text column
                // is the chunk's content; vectors live in SynapseKit
                // (not inline), so the vector input is empty.
                let contentBytes: [UInt8]
                if case let .text(text) = values["text"] ?? .null {
                    contentBytes = Array(text.utf8)
                } else {
                    contentBytes = []
                }
                return MerkleHash.leaf(
                    drawerId: rowKey,
                    content: contentBytes,
                    vectors: []
                )
            },
            parentChainProvider: { table, rowKey in
                cache.get(rowKey)
            }
        )

        self.hashConfig = config
        self.dirtyChainSink = dirtyChainSink
        self.hashingRowStore = HashingRowStore(
            backing: storage.rowStore,
            config: config,
            dirtyChainSink: dirtyChainSink
        )
    }
}
