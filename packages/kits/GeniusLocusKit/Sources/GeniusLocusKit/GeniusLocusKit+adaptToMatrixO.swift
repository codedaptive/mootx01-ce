// GeniusLocusKit+adaptToMatrixO.swift
//
// The MatrixTier-to-MatrixO adapter for pairwise association rule mining
// (GeniusLocusKit+mineAssociationRules.swift).

import Foundation
import OSLog
import SubstrateML
import SubstrateTypes

// MARK: - Internal helpers (same-actor access only)

extension GeniusLocusKit {


    /// Adapt a `MatrixTier` snapshot to a `MatrixO` for the ARM engine.
    ///
    /// Step 1: build a fieldPath vocabulary (sorted, capped at 64) from
    ///         all coordinate fieldPaths in `coOccurrence`.
    ///
    /// Step 2: project each `MatrixValueCoord` to `(field: UInt8, value: UInt8)`
    ///         using the vocabulary index as the field and the value mapping
    ///         below. Coordinates that can't be projected are skipped.
    ///
    ///   `.integer(n)` → value = `UInt8(n & 0x3F)` (low 6 bits, 0..63).
    ///   `.bitmap(v)` where `v` has exactly ONE set bit → value = bit position.
    ///   Multi-bit `.bitmap`, `.string`, `.bytes`, `.null` → skipped.
    ///
    /// Step 3: for each surviving coOccurrence entry (canonical upper-triangle
    ///         pair), emit BOTH ordered `(a, b)` and `(b, a)` cells in the
    ///         MatrixO so ARM's canonical-order scan sees both directed rules.
    ///
    /// Step 4: add diagonal `O[A,A] = liveRowCount` for each observed item.
    ///         This is a conservative upper-bound estimate (see the header of
    ///         GeniusLocusKit+mineAssociationRules.swift).
    func adaptToMatrixO(_ tier: MatrixTier) -> (matrix: MatrixO, rowCount: Int64) {
        guard !tier.coOccurrence.isEmpty, tier.liveRowCount > 0 else {
            return (MatrixO(), 0)
        }

        // Step 1 — vocabulary.
        var pathSet = Set<String>()
        for key in tier.coOccurrence.keys {
            pathSet.insert(key.a.fieldPath)
            pathSet.insert(key.b.fieldPath)
        }
        let vocab = Array(pathSet.sorted().prefix(64))

        // Closure: project a MatrixValueCoord to CooccurrenceKey-compatible
        // (field, value) — both guaranteed in 0..63. Returns nil on skip.
        func project(_ coord: MatrixValueCoord) -> (UInt8, UInt8)? {
            guard let idx = vocab.firstIndex(of: coord.fieldPath) else { return nil }
            let field = UInt8(idx) // 0..63 because vocab is capped at 64
            switch coord.value {
            case .integer(let n):
                // Low 6 bits → safe for CooccurrenceKey's field-value precondition.
                return (field, UInt8(n & 0x3F))
            case .bitmap(let b) where b.nonzeroBitCount == 1:
                // Single-bit bitmap: bit position is the canonical Item.value
                // used by RowAttributeView for bitmap fields. Bit positions
                // are always 0..63 for a UInt64 operand.
                return (field, UInt8(b.trailingZeroBitCount))
            default:
                // Multi-bit bitmaps, strings, bytes, null: no lossless 6-bit
                // encoding exists, so these coordinates are skipped.
                return nil
            }
        }

        // Steps 2 + 3: emit off-diagonal cells.
        var rawEntries: [(key: CooccurrenceKey, count: Int64)] = []
        rawEntries.reserveCapacity(tier.coOccurrence.count * 2)

        var seenItems: Set<Item> = []

        for (matKey, count) in tier.coOccurrence {
            guard let (fA, vA) = project(matKey.a),
                  let (fB, vB) = project(matKey.b) else { continue }

            let itemA = Item(field: fA, value: vA)
            let itemB = Item(field: fB, value: vB)
            guard itemA != itemB else { continue }

            seenItems.insert(itemA)
            seenItems.insert(itemB)

            // Emit both directed cells; MatrixO.init deduplicates and sorts.
            rawEntries.append((
                key: CooccurrenceKey(fieldI: fA, valueI: vA, fieldJ: fB, valueJ: vB),
                count: count
            ))
            rawEntries.append((
                key: CooccurrenceKey(fieldI: fB, valueI: vB, fieldJ: fA, valueJ: vA),
                count: count
            ))
        }

        // Step 4: diagonal O[A,A] = liveRowCount (conservative upper bound).
        let diagCount = tier.liveRowCount
        for item in seenItems {
            rawEntries.append((
                key: CooccurrenceKey(
                    fieldI: item.field, valueI: item.value,
                    fieldJ: item.field, valueJ: item.value
                ),
                count: diagCount
            ))
        }

        return (MatrixO(entries: rawEntries), tier.liveRowCount)
    }
}
