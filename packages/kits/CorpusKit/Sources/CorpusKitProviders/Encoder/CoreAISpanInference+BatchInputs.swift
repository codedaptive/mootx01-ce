// CoreAISpanInference+BatchInputs.swift
//
// The `[B, L]` row-major input buffers `CoreAISpanInference` builds for one
// chunk of texts.

import Foundation
import CorpusKit

import CoreAI

extension CoreAISpanInference {

    /// The `[B, L]` row-major buffers for one chunk. `rows` is the chunk's
    /// real row count; the buffers hold `shape.rows` rows of `shape.length`
    /// positions, the planned shape that holds the chunk. Real rows are
    /// padded with `padTokenID`, attention 1 on real tokens and 0 on the
    /// pad; the rows past `rows` are all pad and all mask 0, and `run` drops
    /// them. A token list that is
    /// empty (text with no tokens) is a real row of masked pad, so every row
    /// has a position for the model to read. Ids are Int16: both pinned
    /// vocabularies hold 30,522 ids (the factory loads only a `vocab.txt`
    /// whose digest is the manifest's), and the export refuses one above
    /// 32,767, so the narrowing never drops a bit.
    struct BatchInputs: Equatable {
        let rows: Int
        let shape: InferenceShape
        let ids: [Int16]
        let mask: [Float16]

        /// The asset entrypoint for the padded shape.
        var entrypoint: String { shape.entrypointName }
    }

    static func batchInputs(tokenLists: [[Int32]], shape: InferenceShape, padTokenID: Int32) -> BatchInputs {
        let length = shape.length
        var ids = [Int16](repeating: Int16(truncatingIfNeeded: padTokenID), count: shape.cells)
        var mask = [Float16](repeating: 0, count: shape.cells)
        for (row, tokens) in tokenLists.enumerated() {
            let base = row * length
            for (i, token) in tokens.enumerated() {
                ids[base + i] = Int16(truncatingIfNeeded: token)
                mask[base + i] = 1
            }
        }
        return BatchInputs(rows: tokenLists.count, shape: shape, ids: ids, mask: mask)
    }
}
