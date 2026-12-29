// HammingNNHit.swift: one top-K Hamming-NN result row.

import Foundation

public struct HammingNNHit: Hashable, Sendable {
    public let rowID: UUID
    public let distance: Int

    public init(rowID: UUID, distance: Int) {
        self.rowID = rowID
        self.distance = distance
    }
}
