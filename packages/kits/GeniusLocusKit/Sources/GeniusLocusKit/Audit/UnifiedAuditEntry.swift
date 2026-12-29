// UnifiedAuditEntry.swift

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

// MARK: - Entry

/// One immutable entry in the unified audit log.
///
/// `id` is a deterministic SHA-256 content hash over the wire encoding
/// of every other field. Two replicas producing the same logical
/// mutation produce identical IDs and the G-Set deduplicates them on
/// merge. `originRowID` carries the source row for derived mutations
/// (e.g. associations referring back to a captured drawer); when
/// absent the entry's own `rowID` is the origin.
public struct UnifiedAuditEntry: Hashable, Sendable, Codable {
    public let id: [UInt8]
    public let tier: AuditTier
    public let hlc: HLC
    public let verb: UnifiedAuditVerb
    public let rowID: UUID
    public let fieldPath: String
    public let beforeValue: UnifiedAuditValue
    public let afterValue: UnifiedAuditValue
    public let originRowID: UUID?

    public init(tier: AuditTier,
                hlc: HLC,
                verb: UnifiedAuditVerb,
                rowID: UUID,
                fieldPath: String,
                beforeValue: UnifiedAuditValue,
                afterValue: UnifiedAuditValue,
                originRowID: UUID? = nil) {
        self.tier = tier
        self.hlc = hlc
        self.verb = verb
        self.rowID = rowID
        self.fieldPath = fieldPath
        self.beforeValue = beforeValue
        self.afterValue = afterValue
        self.originRowID = originRowID
        self.id = Self.computeID(
            tier: tier, hlc: hlc, verb: verb, rowID: rowID,
            fieldPath: fieldPath, beforeValue: beforeValue,
            afterValue: afterValue, originRowID: originRowID
        )
    }

    /// Explicit-ID initializer for decode paths that must trust the
    /// wire ID rather than recompute it. Precondition matches the
    /// SHA-256 32-byte invariant.
    public init(id: [UInt8],
                tier: AuditTier,
                hlc: HLC,
                verb: UnifiedAuditVerb,
                rowID: UUID,
                fieldPath: String,
                beforeValue: UnifiedAuditValue,
                afterValue: UnifiedAuditValue,
                originRowID: UUID? = nil) {
        precondition(id.count == 32, "audit id must be 32-byte SHA-256")
        self.id = id
        self.tier = tier
        self.hlc = hlc
        self.verb = verb
        self.rowID = rowID
        self.fieldPath = fieldPath
        self.beforeValue = beforeValue
        self.afterValue = afterValue
        self.originRowID = originRowID
    }
}
