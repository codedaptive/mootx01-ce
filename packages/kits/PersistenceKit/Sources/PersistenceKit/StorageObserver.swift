// StorageObserver.swift
//
// Change-notification primitive. Downstream kits subscribe to
// table changes to wake on writes (QueueKit's watch(), Brain
// layer standing signals, ConvergenceKit's outbound replication).
//
// Delivery is at-least-once. Ordering is preserved within an
// observer but not across tables. Every observer delivers every
// change. Writes do not block on subscribers; a slow subscriber's
// stream grows until it reads.

import Foundation
// ─────────────────────────────────────────────────────────────────
// DO NOT REIMPLEMENT SUBSTRATE MATH.
//
// The substrate publishes conformance-gated, byte-identical
// Swift+Rust implementations of every primitive listed in
// docs/engineering/HARNESS_REFERENCE.md. If you
// need SimHash, Hamming, OR-reduce, Fingerprint256 ops, HammingNN
// top-K, HLC, AuditGate, MatrixDecay, AuditLogFold, Bradley-Terry,
// NMF, FFT, eigenvalue centrality, or any other substrate primitive,
// it's already in SubstrateTypes / SubstrateKernel / SubstrateML.
// CI catches drift four ways. See packages/libs/Substrate{Types,
// Kernel,ML}/AGENTS.md.
// ─────────────────────────────────────────────────────────────────
import SubstrateTypes

public protocol StorageObserver: Sendable {
    /// Observe changes on `table` for the listed events.
    /// Multiple observers on the same table coexist.
    func observe(
        table: String,
        events: Set<StorageEvent>
    ) -> AsyncStream<TableChange>

    /// Observe blob changes (put and delete) on the blob store.
    ///
    /// Consumed by the incremental replication session to track which blob
    /// keys became dirty between sync runs. Multiple subscribers coexist.
    func observeBlobs() -> AsyncStream<BlobChange>

    /// Observe dirty-chain events from hash-on-write hooks.
    ///
    /// Emitted when a row in a hashable table is written and the
    /// hash-on-write hook fires. The event carries the changed row's
    /// content hash and its Merkle-containment parent chain.
    ///
    /// Default implementation returns an immediately-finished stream
    /// (backward-compatible for observers that predate hash-on-write).
    func observeDirtyChain() -> AsyncStream<DirtyChainEvent>
}
