import Foundation
import SynapseKit

/// The corpus-facing direct Arctic reader. The query encoder remains owned by
/// GLK's registered model; this adapter reads only existing serving span rows.
public struct ArcticSpanReader: Sendable {
    public let vectors: VectorStore
    public init(vectors: VectorStore) { self.vectors = vectors }

    public func read(queryVector: [Float], modelID: String,
                     admittedSourceVersions: [String: String], limit: Int) async throws -> [SpanVectorHit] {
        try await vectors.nearestSpans(queryVector: queryVector, modelID: modelID,
            admitted: Set(admittedSourceVersions.keys), currentVersions: admittedSourceVersions,
            limit: limit)
    }
}
