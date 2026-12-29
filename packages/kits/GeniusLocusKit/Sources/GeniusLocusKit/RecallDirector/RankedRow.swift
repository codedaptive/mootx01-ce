// RankedRow.swift — GeniusLocusKit

import Foundation

/// One row the Ranker returns: its slot index, id, score and 1-based final
/// rank in the selected order.
struct RankedRow: Sendable, Equatable {
    let index: Int
    let id: String
    let score: Float
    let rank: Int
}
