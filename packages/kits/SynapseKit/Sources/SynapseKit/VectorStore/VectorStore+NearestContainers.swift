// VectorStore+NearestContainers.swift
// Nearest container-vector search.

import Foundation

extension VectorStore {

    /// Exact cosine over caller-admitted container ids. The caller applies
    /// the live cohort and access filter before passing ids here.
    public func nearestContainers(queryVector: [Float], spanModelID: String,
                                  spanGeneration: Int64, admittedRevisions: [String: String],
                                  limit: Int) async throws -> [ContainerVectorRow] {
        guard limit > 0, !queryVector.isEmpty, queryVector.allSatisfy(\.isFinite) else { return [] }
        try shadowAdmission?.enterOrdinary()
        defer { shadowAdmission?.leaveOrdinary() }
        guard try await _servingGeneration(for: spanModelID) == spanGeneration else {
            throw ContainerVectorError.generationChanged
        }
        let qnorm = sqrt(queryVector.reduce(Float.zero) { $0 + $1 * $1 })
        guard qnorm > 0 else { return [] }
        var output: [ContainerVectorRow] = []
        for nodeID in admittedRevisions.keys.sorted() {
            guard let revision = admittedRevisions[nodeID] else { continue }
            let modelID = Self.containerModelID(spanModelID: spanModelID,
                spanGeneration: spanGeneration, revision: revision)
            guard let payload = try await getPayload(itemID: nodeID, vectorIndex: 0,
                modelID: modelID), payload.kind == .container,
                payload.bytes.count == queryVector.count * 4 else { continue }
            var values: [Float] = []
            values.reserveCapacity(queryVector.count)
            for i in stride(from: 0, to: payload.bytes.count, by: 4) {
                let bits = UInt32(payload.bytes[i]) | UInt32(payload.bytes[i+1]) << 8
                    | UInt32(payload.bytes[i+2]) << 16 | UInt32(payload.bytes[i+3]) << 24
                values.append(Float(bitPattern: bits))
            }
            guard values.allSatisfy(\.isFinite) else { continue }
            let norm = sqrt(values.reduce(Float.zero) { $0 + $1 * $1 })
            guard norm > 0 else { continue }
            let dot = zip(values, queryVector).reduce(Float.zero) { partial, pair in
                partial + pair.0 * pair.1
            }
            output.append(.init(nodeID: nodeID, coefficients: values, score: dot / (norm * qnorm)))
        }
        guard try await _servingGeneration(for: spanModelID) == spanGeneration else {
            throw ContainerVectorError.generationChanged
        }
        return Array(output.sorted { $0.score == $1.score ? $0.nodeID < $1.nodeID
            : $0.score > $1.score }.prefix(limit))
    }
}
