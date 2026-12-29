// FormalConceptAnalysis.swift
// This file is over 150 lines because `FormalContext` is one type whose derivation operators and miner
// bitset forms read its private `attributeRows`, `rowAttributes` and `attributeIndex`.
//
// Bounded Formal Concept Analysis over a materialized `FormalContext`.
// FCA finds *exact* attribute closures — the concepts that emerge from
// observed data rather than the authored taxonomy — distinct from
// Louvain (graph communities), NMF (soft themes), and Hamming recall
// (nearby fingerprints).
//
// The engine is pure data-in / data-out: it takes a fully-materialized
// `FormalContext` (rows × attributes) and reads no estate, no
// `MatrixO`, no clocks. Randomness is injected via an explicit seed
// (StabilityEstimator uses SplitMix64 seeded from the caller's seed XOR
// the concept's FNV hash). Building a context from the estate (which
// rows carry which `(field,value)` attributes) is the coupled part and
// lives in the cognition tier, NOT this pure engine — CognitionKit's
// `FormalConcepts` recipe builds the context from recalled drawers.
//
// Bounding contract (the reason this is "bounded" FCA):
//   - NO full concept-lattice enumeration anywhere. Concepts are
//     seeded by default only from frequent single attributes (`.single`
//     mode). `.multi` mode additionally seeds from frequent 2-attribute
//     pairs (capped by `maxSeeds`); still one closure per seed;
//     deduplicated by intent.
//   - NO exact Kuznetsov stability. Exact stability is exponential
//     (subset enumeration over the extent), so it is never computed.
//     When `BoundedConceptMiner.stabilityBudget > 0`, the
//     sampled `StabilityEstimator` populates `FormalConcept.stability`.
//     The field remains `nil` when `stabilityBudget == 0` (the default).

import Foundation
import SubstrateTypes

/// A materialized formal context: `rowCount` rows × a deduplicated,
/// sorted attribute universe, stored as bitsets in both directions
/// (rows-per-attribute and attributes-per-row) so the two derivation
/// operators are plain word-wise intersections.
///
/// Rows are addressed by a context-local 0-based index. The `RowID`
/// typealias is nested (not top-level) because consumers that also
/// import LocusKit would encounter a top-level `RowID = String`
/// collision; the cognition-tier estate wrapper (CognitionKit
/// `FormalConcepts`) maps estate row identifiers to these indices.
public struct FormalContext: Sendable {
    /// Context-local 0-based row index. Nested to avoid colliding
    /// with `LocusKit.RowID` (a `String`) on a consumer's import
    /// surface when both modules are imported together.
    public typealias RowID = UInt32

    /// The deduplicated attribute universe, ascending. Index in this
    /// array is the attribute's bit position in row bitsets.
    public let attributes: [FormalAttribute]

    /// Number of rows the context was materialized over.
    public let rowCount: Int

    /// `attributes[i]` → bitset over rows carrying that attribute.
    private let attributeRows: [FCABitSet]

    /// row → bitset over attribute indices that row carries.
    private let rowAttributes: [FCABitSet]

    /// attribute → its index in `attributes` (closure-operator lookup).
    private let attributeIndex: [FormalAttribute: Int]

    /// Materializes a context from `RowAttributeView` rows.
    ///
    /// Each `(field, value)` pair in a view becomes one `FormalAttribute`:
    ///   - `namespace = "row"` — marks origin as row-replay data.
    ///   - `key      = String(field)` — the vocabulary-index field.
    ///   - `value    = String(value)` — the attribute value (bit position
    ///     for bitmap fields, low-byte integer for integer fields).
    ///
    /// Row order in the returned context matches the order of `views`.
    /// Rows that carry zero attributes (empty `attributes` array) are
    /// retained as empty-row contexts: they contribute no attributes
    /// but do affect the extent of the empty intent.
    ///
    /// This factory is the shared entry point for FCA and Apriori over
    /// the audit log (cookbook §5.3 / §6.3). Build `views` with
    /// `RowAttributeView.from(auditEntries:)`.
    public static func from(rowAttributeViews views: [RowAttributeView]) -> FormalContext {
        let rows = views.map { view in
            view.attributes.map { a in
                FormalAttribute(namespace: "row", key: String(a.field), value: String(a.value))
            }
        }
        return FormalContext(rows: rows)
    }

    /// Materializes a context from per-row attribute sets. Row `i` of
    /// `rows` becomes `RowID(i)`. Duplicate attributes within a row
    /// are collapsed; the attribute universe is the sorted union
    /// across all rows.
    public init(rows: [[FormalAttribute]]) {
        let rowCount = rows.count
        let universe = Array(Set(rows.flatMap { $0 })).sorted()
        var index: [FormalAttribute: Int] = [:]
        index.reserveCapacity(universe.count)
        for (i, attribute) in universe.enumerated() { index[attribute] = i }

        var attributeRows = Array(
            repeating: FCABitSet(bitCount: rowCount), count: universe.count
        )
        var rowAttributes = Array(
            repeating: FCABitSet(bitCount: universe.count), count: rowCount
        )
        for (row, rowAttrs) in rows.enumerated() {
            for attribute in rowAttrs {
                // Force-unwrap is safe: `universe` is the union of all
                // row attributes, so every attribute has an index.
                let a = index[attribute]!
                attributeRows[a].set(row)
                rowAttributes[row].set(a)
            }
        }

        self.attributes = universe
        self.rowCount = rowCount
        self.attributeRows = attributeRows
        self.rowAttributes = rowAttributes
        self.attributeIndex = index
    }

    // MARK: - Derivation operators

    /// The extent of an intent: every row carrying *all* of the given
    /// attributes, ascending. Standard FCA semantics: the empty
    /// intent's extent is all rows; an attribute absent from the
    /// context constrains the extent to empty.
    public func extent(of intent: [FormalAttribute]) -> [RowID] {
        extentBits(of: intent).setBits.map { RowID($0) }
    }

    /// The intent of an extent: every attribute carried by *all* of
    /// the given rows, ascending. Standard FCA semantics: the empty
    /// extent's intent is all attributes. Row indices `>= rowCount`
    /// never occur in engine output and are ignored here (they
    /// reference no row, so they cannot constrain the intersection).
    public func intent(of extent: [RowID]) -> [FormalAttribute] {
        var bits = FCABitSet(bitCount: attributes.count, allSet: true)
        for row in extent where Int(row) < rowCount {
            bits.formIntersection(rowAttributes[Int(row)])
        }
        return bits.setBits.map { attributes[$0] }
    }

    /// The closure of an intent: `intent(extent(intent))` — the
    /// largest attribute set shared by exactly the rows the input
    /// selects. Idempotent: `closure(closure(x)) == closure(x)`.
    public func closure(of intent: [FormalAttribute]) -> [FormalAttribute] {
        var bits = FCABitSet(bitCount: attributes.count, allSet: true)
        let rows = extentBits(of: intent)
        for row in rows.setBits {
            bits.formIntersection(rowAttributes[row])
        }
        return bits.setBits.map { attributes[$0] }
    }

    // MARK: - Internal bitset forms (shared by the miner)

    /// `extent(of:)` in bitset form, before the sorted-array boundary.
    internal func extentBits(of intent: [FormalAttribute]) -> FCABitSet {
        var bits = FCABitSet(bitCount: rowCount, allSet: true)
        for attribute in intent {
            guard let a = attributeIndex[attribute] else {
                // Unknown attribute: no row carries it.
                return FCABitSet(bitCount: rowCount)
            }
            bits.formIntersection(attributeRows[a])
        }
        return bits
    }

    /// Rows carrying the attribute at universe index `a` (the miner's
    /// single-attribute support source).
    internal func rowsBits(ofAttributeAt a: Int) -> FCABitSet {
        attributeRows[a]
    }

    /// The intent (as sorted attributes) of a row bitset — the miner's
    /// closure step without re-deriving the extent.
    internal func intentAttributes(ofRowBits rows: FCABitSet) -> [FormalAttribute] {
        var bits = FCABitSet(bitCount: attributes.count, allSet: true)
        for row in rows.setBits {
            bits.formIntersection(rowAttributes[row])
        }
        return bits.setBits.map { attributes[$0] }
    }
}
