
import struct ContextDistillLib.ReferenceExpansionLimits
import EideticLib
import Foundation
import LocusKit
import SubstrateTypes
import SynapseKit
import EngramLib
import SubstrateKernel
import SubstrateML

extension GeniusLocusKit {
    /// Maps each sentence of the joined cluster text back to the piece
    /// (constituent) whose region it starts in, yielding the per-sentence
    /// timestamp vector the distillation pipeline's TypedDecayWeighting
    /// branch consumes. Piece start offsets are accumulated over
    /// the join; sentences are located in order with a moving cursor (they
    /// are contiguous substrings of the joined text). Returns nil if any
    /// sentence cannot be located — fail-quiet to the pipeline's uniform
    /// document-frequency branch, never a crash.
    static func sentenceTimestamps(
        sentences: [String],
        pieces: [(text: String, timestamp: Date)],
        separator: String,
        combined: String
    ) -> [Date]? {
        guard !sentences.isEmpty, !pieces.isEmpty else { return nil }
        var pieceStarts: [(start: Int, timestamp: Date)] = []
        var offset = 0
        for (index, piece) in pieces.enumerated() {
            pieceStarts.append((start: offset, timestamp: piece.timestamp))
            offset += piece.text.count
            if index < pieces.count - 1 { offset += separator.count }
        }
        var result: [Date] = []
        var cursor = combined.startIndex
        for sentence in sentences {
            guard let found = combined.range(
                of: sentence, range: cursor..<combined.endIndex) else { return nil }
            let startOffset = combined.distance(
                from: combined.startIndex, to: found.lowerBound)
            guard let timestamp = pieceStarts.last(
                where: { $0.start <= startOffset })?.timestamp else { return nil }
            result.append(timestamp)
            cursor = found.upperBound
        }
        return result
    }
}
