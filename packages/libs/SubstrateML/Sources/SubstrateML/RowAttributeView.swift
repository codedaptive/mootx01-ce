// RowAttributeView.swift
//
// Shared row-replay shape for multi-antecedent mining (Apriori, FCA).
//
// `RowAttributeView` is a pure value type that exposes one row's
// categorical features as a sorted `[(field: UInt8, value: UInt8)]`
// list — the same `Item`-compatible shape `AssociationRuleMining`
// uses, so engines built on that primitive can consume both the
// pairwise (MatrixO) and the row-replay (RowAttributeView) inputs
// without an intermediate translation layer.
//
// Input shape: `RowAuditEntry` is the SubstrateML-native audit-entry
// type. GeniusLocusKit's `EstateAssociationRuleMining` converts its
// `UnifiedAuditEntry` stream into `RowAuditEntry` values before
// calling the factory. Keeping `RowAuditEntry` in SubstrateML avoids
// a layering inversion (SubstrateML is below GeniusLocusKit; it
// cannot import GLK types).
//
// Extraction rules (cookbook §5.3 / §6.1):
//
//   .bitmap(v)  — each set bit at position p (0..63) becomes one
//                 attribute: field = fieldPath vocab index,
//                 value = p (bit position). Mirrors F-matrix
//                 bit-decomposition from applyCapture.
//
//   .integer(n) — one attribute: field = fieldPath vocab index,
//                 value = UInt8(n & 0xFF). Low byte only; fixtures
//                 must keep values < 256.
//
//   .null       — dropped (no categorical content).
//
// The shared vocabulary is built once per `from(auditEntries:)` call
// by collecting all distinct fieldPath strings, sorting
// alphabetically, and assigning indices 0..min(N-1, 63). The
// vocabulary is NOT embedded in the returned views; it is an
// implementation detail of the factory. Callers that need consistent
// cross-call vocabularies should merge their entry lists before
// calling.
//
// FCA usage: `FormalContext` materialisation builds its object×attribute
// incidence matrix from the same `RowAuditEntry` input.

import Foundation
import SubstrateTypes

// MARK: - RowAttributeView

/// One row's categorical features in the flat `(field, value)` shape
/// used by `AprioriMining` and `FormalConceptAnalysis`.
///
/// Produced by `RowAttributeView.from(auditEntries:)` or by direct
/// initialisation for testing and for engines that derive views from
/// sources other than the audit log.
///
/// Attribute ordering is sorted ascending by `(field, value)` for
/// deterministic equality, hashing, and itemset operations across
/// languages.
public struct RowAttributeView: Hashable, Sendable, Equatable {

    /// The row this view describes.
    public let rowID: UUID

    /// The storage tier this row came from (raw string value).
    public let tier: String

    /// Sorted `(field, value)` attribute pairs for this row.
    ///
    /// `field` is a per-factory vocabulary index (0..63) over
    /// distinct fieldPath strings in the input batch.
    ///
    /// `value` is either a bitmap bit-position (0..63) for
    /// `.bitmap` fields or the low byte of an `.integer` value.
    public let attributes: [(field: UInt8, value: UInt8)]

    /// Direct initialiser — available for tests and for downstream
    /// engines that supply their own views.
    public init(rowID: UUID, tier: String, attributes: [(field: UInt8, value: UInt8)]) {
        self.rowID = rowID
        self.tier = tier
        self.attributes = attributes.sorted {
            if $0.field != $1.field { return $0.field < $1.field }
            return $0.value < $1.value
        }
    }

    // Explicit Equatable — tuple arrays cannot auto-synthesize conformance.
    public static func == (lhs: RowAttributeView, rhs: RowAttributeView) -> Bool {
        guard lhs.rowID == rhs.rowID,
              lhs.tier == rhs.tier,
              lhs.attributes.count == rhs.attributes.count else { return false }
        for i in 0..<lhs.attributes.count {
            if lhs.attributes[i].field != rhs.attributes[i].field { return false }
            if lhs.attributes[i].value != rhs.attributes[i].value { return false }
        }
        return true
    }

    public func hash(into hasher: inout Hasher) {
        hasher.combine(rowID)
        hasher.combine(tier)
        for a in attributes {
            hasher.combine(a.field)
            hasher.combine(a.value)
        }
    }
}
