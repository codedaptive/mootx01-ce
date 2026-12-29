import Foundation
import PersistenceKit
// ─────────────────────────────────────────────────────────────────
// DO NOT REIMPLEMENT SUBSTRATE MATH.
// Substrate primitives are conformance-gated across both ports; a local copy drifts.
// See packages/libs/Substrate{Types,Kernel,ML}/AGENTS.md.
// ─────────────────────────────────────────────────────────────────
import SubstrateLib
import SubstrateTypes

/// Bitmap aggregates for one container (wing or room).
///
/// Three OR fields are an over-approximation (upper bound) of the active
/// drawer set; one AND field is an under-approximation (lower bound) of
/// the active drawers' operationalBitmap. See ContainerFingerprintStore.swift's header for the
/// soundness argument for each direction.
public struct ContainerFingerprint: Sendable, Equatable {
    /// Bitwise OR of every active drawer's adjectiveBitmap in this container.
    public var adjective: Int64
    /// Bitwise OR of every active drawer's operationalBitmap in this container.
    public var operational: Int64
    /// Bitwise OR of every active drawer's provenance in this container.
    public var provenance: Int64
    /// Bitwise AND of every active drawer's operationalBitmap in this container.
    /// Under-approximation: default -1 (AND-identity, all bits set) so an
    /// absent/empty container does not falsely satisfy any AND-check.
    /// Only `rebuildAll` can raise a bit; captures and clears can only lower.
    public var operationalAnd: Int64

    /// OR-identity (zero element): all OR fields zero, AND field at the
    /// AND-identity (-1, all bits set). Starting value for fold operations.
    public static let zero = ContainerFingerprint(adjective: 0, operational: 0, provenance: 0)

    /// Full initializer. `operationalAnd` defaults to -1 (AND-identity) so
    /// callers that only deal with OR fields (tests) need not supply it.
    public init(adjective: Int64, operational: Int64, provenance: Int64,
                operationalAnd: Int64 = -1) {
        self.adjective = adjective
        self.operational = operational
        self.provenance = provenance
        self.operationalAnd = operationalAnd
    }

    /// Merge two container fingerprints: OR the three OR fields (via
    /// `SubstrateTypes.ORReduce.reduce`, cookbook § 8.5), AND the
    /// operationalAnd fields.
    ///
    /// `operationalAnd` is combined with `&`, outside ORReduce. The OR is
    /// commutative, associative, and idempotent (CRDT join); the AND is
    /// likewise, so fold order is irrelevant to the result.
    ///
    /// Callers constructing a delta for `orInto` must set `operationalAnd`
    /// to the drawer's actual operationalBitmap (not -1) to make the AND
    /// fold meaningful. See `orIn` for the canonical call site.
    public func merging(_ other: ContainerFingerprint) -> ContainerFingerprint {
        let lhs = Fingerprint256(
            block0: UInt64(bitPattern: adjective),
            block1: UInt64(bitPattern: operational),
            block2: UInt64(bitPattern: provenance),
            block3: 0)
        let rhs = Fingerprint256(
            block0: UInt64(bitPattern: other.adjective),
            block1: UInt64(bitPattern: other.operational),
            block2: UInt64(bitPattern: other.provenance),
            block3: 0)
        let merged = ORReduce.reduce([lhs, rhs])
        return ContainerFingerprint(
            adjective: Int64(bitPattern: merged.block0),
            operational: Int64(bitPattern: merged.block1),
            provenance: Int64(bitPattern: merged.block2),
            operationalAnd: operationalAnd & other.operationalAnd)
    }
}
