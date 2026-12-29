// UnifiedAuditLog+entries.swift

import Foundation
import MootProductIdentity
import SubstrateKernel
import OSLog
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

extension UnifiedAuditLog {
    /// All entries in HLC order, regardless of tier. Stable secondary
    /// keys (tier rawValue, then id) keep ordering deterministic even
    /// for entries that share an HLC.
    public var orderedEntries: [UnifiedAuditEntry] {
        entries.values.sorted { Self.compareOrdering($0, $1) }
    }

    /// Entries restricted to a single tier, in HLC order.
    public func entries(tier: AuditTier) -> [UnifiedAuditEntry] {
        entries.values.filter { $0.tier == tier }
            .sorted { Self.compareOrdering($0, $1) }
    }

    /// Entries scoped to one row, in HLC order. Rows are tier-scoped
    /// (a LocusKit row UUID and a CorpusKit row UUID live in different
    /// namespaces), so the caller passes the tier the row belongs to.
    public func entries(forRow rowID: UUID, tier: AuditTier) -> [UnifiedAuditEntry] {
        entries.values.filter { $0.rowID == rowID && $0.tier == tier }
            .sorted { Self.compareOrdering($0, $1) }
    }

    /// Entries strictly newer than `cutoff`. Used by sync to ship the
    /// delta to a peer.
    public func entries(since cutoff: HLC) -> [UnifiedAuditEntry] {
        entries.values.filter { $0.hlc > cutoff }
            .sorted { Self.compareOrdering($0, $1) }
    }

    /// Entries with HLC at or before `asOf`. Drives the asOf
    /// reconstruction in `AuditProjection`.
    public func entries(asOf cutoff: HLC) -> [UnifiedAuditEntry] {
        entries.values.filter { $0.hlc <= cutoff }
            .sorted { Self.compareOrdering($0, $1) }
    }
}
