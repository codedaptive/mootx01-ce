// CoreAIPairInference+BatchInputs.swift
//
// The `[B, L]` row-major input buffers for one chunk of pairs, in the
// Float16 the cross encoder's embed and encode assets take.

import ModelRuntimeKit
import CorpusKit

extension CoreAIPairInference {

    /// The buffers for one chunk of pairs. `rows` is the chunk's real pair
    /// count; each buffer holds `shape.rows` rows of `shape.length`
    /// positions, the planned shape that holds the chunk. Real rows are
    /// padded with the pad token id, attention 1 on real tokens and 0 on the
    /// pad, segment ids 0 on the pad; the rows past `rows` are all pad and
    /// all mask 0, and `logits(for:)` drops their logits. An empty pair is a
    /// real row of masked pad so every row has a position to read. `hi` and
    /// `lo` are the ids' base-256 digits (`TokenIDSplit.hiLo`), pad included.
    struct BatchInputs: Equatable {
        let rows: Int
        let shape: InferenceShape
        let hi: [Float16]
        let lo: [Float16]
        let types: [Float16]
        let mask: [Float16]
    }

    /// - Throws: `EncoderError.inferenceFailed` when a token id (or the pad
    ///   id) is outside `0...524_287`, the hi/lo form's range.
    static func batchInputs(pairs: [PairTokens], shape: InferenceShape, padTokenID: Int32) throws -> BatchInputs {
        let length = shape.length
        var ids = [Int](repeating: Int(padTokenID), count: shape.cells)
        var mask = [Float16](repeating: 0, count: shape.cells)
        var types = [Float16](repeating: 0, count: shape.cells)
        for (row, pair) in pairs.enumerated() {
            let base = row * length
            for (i, token) in pair.ids.enumerated() {
                ids[base + i] = Int(token)
                mask[base + i] = 1
                types[base + i] = i < pair.tokenTypeIDs.count ? Float16(pair.tokenTypeIDs[i]) : 0
            }
        }
        let planes: [[Float16]]
        do {
            planes = try TokenIDSplit.hiLo.float16Planes(ids)
        } catch {
            throw EncoderError.inferenceFailed("a token id is outside 0...524_287, the hi/lo form's range")
        }
        return BatchInputs(rows: pairs.count, shape: shape, hi: planes[0], lo: planes[1], types: types, mask: mask)
    }
}
