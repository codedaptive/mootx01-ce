import Foundation
import SubstrateKernel

extension VectorStore {
    /// Search the serving Arctic span rows independently of BM25. `admitted`
    /// is the caller's live source set and is applied before top-k. The
    /// stored int8 span rows and Int8Vec kernel are reused; this
    /// method never invokes an encoder or creates another index.
    public func nearestSpans(queryVector: [Float], modelID: String,
                             admitted: Set<String>, currentVersions: [String: String] = [:],
                             limit: Int) async throws -> [SpanVectorHit] {
        guard limit > 0, !queryVector.isEmpty, !admitted.isEmpty,
              queryVector.allSatisfy(\.isFinite) else { return [] }
        try shadowAdmission?.enterOrdinary()
        defer { shadowAdmission?.leaveOrdinary() }
        let generation = try await _servingGeneration(for: modelID)
        var bestBySource: [String: SpanVectorHit] = [:]
        let ids = admitted.sorted()
        for start in stride(from: 0, to: ids.count, by: 256) {
            let batch = Array(ids[start..<min(start + 256, ids.count)])
            let rows = try await spanVectors(itemIDs: batch, modelID: modelID)
            guard try await _servingGeneration(for: modelID) == generation else {
                throw DirectSpanReadError.generationChanged
            }
            for id in batch {
                guard let spans = rows[id] else { continue }
                for span in spans where span.int8.count == queryVector.count {
                    if let current = currentVersions[id], span.contentVersion != current { continue }
                    guard span.scale.isFinite, span.scale > 0 else { continue }
                    let score = Int8Vec.dotQuery(queryVector, q: span.int8, scale: span.scale)
                    guard score.isFinite else { continue }
                    let hit = SpanVectorHit(sourceID: id, spanIndex: span.index,
                        startWord: span.startWord, endWord: span.endWord,
                        contentVersion: span.contentVersion, score: score,
                        modelID: modelID, generation: generation)
                    if let old = bestBySource[id] {
                        if score > old.score || (score == old.score && span.index < old.spanIndex) {
                            bestBySource[id] = hit
                        }
                    } else { bestBySource[id] = hit }
                }
            }
        }
        guard try await _servingGeneration(for: modelID) == generation else {
            throw DirectSpanReadError.generationChanged
        }
        return Array(bestBySource.values.sorted {
            if $0.score != $1.score { return $0.score > $1.score }
            return $0.sourceID < $1.sourceID
        }.prefix(limit))
    }
}
