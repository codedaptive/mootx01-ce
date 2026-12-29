// ContainerCentroidFold.swift
//
// The pure fold from source spans, and from child centroids, to a `ContainerCentroid`.

import Foundation

/// Pure fold used by the span-encode duty and explicit affected-container
/// rebuild. Source IDs are deduplicated for the privacy floor, not for span
/// weighting. The source cohort has already passed GLK's sensitivity gate.
public enum ContainerCentroidFold {
    public static func fromSources(nodeID: String, modelID: String, generation: Int64,
        sourceSpans: [String: [[Float]]]) throws -> ContainerCentroid {
        var sum: [Float] = []
        var spans = 0
        var sources = 0
        for id in sourceSpans.keys.sorted() {
            guard let vectors = sourceSpans[id], !vectors.isEmpty else { continue }
            sources += 1
            for vector in vectors {
                guard !vector.isEmpty, vector.allSatisfy(\.isFinite) else {
                    throw ContainerCentroidError.invalidVector
                }
                if sum.isEmpty { sum = [Float](repeating: 0, count: vector.count) }
                guard vector.count == sum.count else { throw ContainerCentroidError.incompatibleSpace }
                for i in vector.indices { sum[i] += vector[i] }
                spans += 1
            }
        }
        return .init(nodeID: nodeID, modelID: modelID, generation: generation,
                     sum: sum, spanCount: spans, distinctSourceCount: sources)
    }

    public static func parent(nodeID: String, children: [ContainerCentroid]) throws -> ContainerCentroid? {
        guard let first = children.first else { return nil }
        let ordered = children.sorted { $0.nodeID < $1.nodeID }
        var sum = [Float](repeating: 0, count: first.sum.count)
        var spanCount = 0
        var sourceCount = 0
        for child in ordered {
            guard child.modelID == first.modelID, child.generation == first.generation,
                  child.sum.count == sum.count else { throw ContainerCentroidError.incompatibleSpace }
            for i in sum.indices { sum[i] += child.sum[i] }
            spanCount += child.spanCount
            sourceCount += child.distinctSourceCount
        }
        return .init(nodeID: nodeID, modelID: first.modelID, generation: first.generation,
                     sum: sum, spanCount: spanCount, distinctSourceCount: sourceCount)
    }
}
