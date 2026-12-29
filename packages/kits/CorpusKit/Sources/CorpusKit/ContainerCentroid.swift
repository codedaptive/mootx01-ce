// ContainerCentroid.swift
//
// The additive state of one container in one encoder vector space.

import Foundation

/// The additive state of one container in one encoder vector space. Every
/// stored span contributes once, so a parent mean weights a child by its span
/// count rather than averaging unequal child means.
public struct ContainerCentroid: Sendable, Equatable, Codable {
    public let nodeID: String
    public let modelID: String
    public let generation: Int64
    public let sum: [Float]
    public let spanCount: Int
    public let distinctSourceCount: Int

    public var mean: [Float] {
        guard spanCount > 0 else { return [] }
        return sum.map { $0 / Float(spanCount) }
    }
    public var publishable: Bool { distinctSourceCount >= 3 && spanCount > 0 }

    public init(nodeID: String, modelID: String, generation: Int64,
                sum: [Float], spanCount: Int, distinctSourceCount: Int) {
        self.nodeID = nodeID; self.modelID = modelID; self.generation = generation
        self.sum = sum; self.spanCount = spanCount
        self.distinctSourceCount = distinctSourceCount
    }
}
