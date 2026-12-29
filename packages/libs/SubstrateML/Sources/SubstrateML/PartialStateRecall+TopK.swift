// PartialStateRecall+TopK.swift
//
// The top-K scan of `PartialStateRecall` (PartialStateRecall.swift).

import Foundation
import SubstrateTypes

extension PartialStateRecall {
    /// Top-K rows by descending partial-match score.
    ///
    /// This is the scalar reference: a straightforward scan over `rows`.
    /// Any batched implementation must produce the same results as this scan.
    ///
    /// Precondition: `k >= 0`. Negative k is a programmer error;
    /// `prefix` would crash — the precondition makes the contract
    /// explicit, matching `HammingNN.topK`'s `k > 0` style.
    public static func topK(
        anchor: Fingerprint256,
        rows: [(rowId: UUID, fingerprint: Fingerprint256)],
        matchBlocks: Set<Int>,
        differBlocks: Set<Int>,
        k: Int
    ) -> [(rowId: UUID, score: Double)] {
        precondition(k >= 0, "k must be non-negative")
        var scored: [(UUID, Double)] = []
        scored.reserveCapacity(rows.count)
        for row in rows {
            let s = score(rowFingerprint: row.fingerprint, anchor: anchor,
                           matchBlocks: matchBlocks, differBlocks: differBlocks)
            scored.append((row.rowId, s))
        }
        scored.sort { $0.1 > $1.1 }
        return Array(scored.prefix(k))
    }
}
