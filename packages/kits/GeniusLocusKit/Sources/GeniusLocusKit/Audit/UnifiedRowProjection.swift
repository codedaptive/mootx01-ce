// UnifiedRowProjection.swift
//
// Deterministic current-state and asOf projection over the unified
// audit log. The projection folds entries from both storage tiers in
// HLC order; the result is a per-(tier, rowID) state snapshot the
// substrate can compare to live storage for recovery and asOf reads.
//
// Cookbook references:
//   §5.1   G-Set CRDT semantics
//   §5.3   Projection rules — last-writer-wins per field-path, HLC ordered
//   §5.5   Reconstruction from audit log
//
// Cross-tier ordering: each row lives in exactly one tier (a LocusKit
// drawer UUID and a CorpusKit chunk UUID live in different namespaces).
// Projection therefore keys by `(tier, rowID)` so a UUID collision
// across tiers — pathologically possible — does not fold one tier's
// state on top of the other.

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
// Specs: SUBSTRATETYPES_SPEC, SUBSTRATEKERNEL_SPEC and SUBSTRATEML_SPEC.
// Drift is caught by `make harness-validate-vectors`.
// ─────────────────────────────────────────────────────────────────
import SubstrateTypes

// MARK: - Projected state

/// State of one row as of the projection's cutoff. The fold records
/// the last value seen per `fieldPath`, the HLC of the last event that
/// affected the row, the verb that produced it, and whether the row
/// reached a tombstone state via `withdraw` / `expunge`.
public struct UnifiedRowProjection: Sendable, Equatable {
    public var tier: AuditTier
    public var rowID: UUID
    public var fields: [String: UnifiedAuditValue]
    public var lastHLC: HLC
    public var lastVerb: UnifiedAuditVerb
    public var withdrawn: Bool
    public var expunged: Bool

    public init(tier: AuditTier,
                rowID: UUID,
                fields: [String: UnifiedAuditValue] = [:],
                lastHLC: HLC = .zero,
                lastVerb: UnifiedAuditVerb = .capture,
                withdrawn: Bool = false,
                expunged: Bool = false) {
        self.tier = tier
        self.rowID = rowID
        self.fields = fields
        self.lastHLC = lastHLC
        self.lastVerb = lastVerb
        self.withdrawn = withdrawn
        self.expunged = expunged
    }
}
