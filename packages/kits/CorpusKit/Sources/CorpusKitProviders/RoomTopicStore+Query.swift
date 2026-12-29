import CorpusKit
import Foundation
import PersistenceKit
import SubstrateML
import SynapseKit

extension RoomTopicStore {
    public func query(roomID: String, query: String, limit: Int,
                      currentDocuments: [RoomTopicDocument],
                      allowedSourceIDs: Set<String>? = nil) async throws -> RoomTopicRead? {
        let model = try Self.modelID(roomID: roomID)
        let generation = try await serving(model)
        guard let (payload, digest) = try await load(model, generation) else { return nil }
        guard !topicBasisNeedsRebuild(payload.members, live: currentDocuments.map {
            .init(id: $0.id, chestID: $0.chestID, revision: $0.revision, digest: $0.digest,
                  state: $0.rawState, tier: $0.rawSensitivity)
        }) else { return nil }
        let terms = defaultKeywordTokens(query)
        let frequencies = Dictionary(terms.map { ($0, 1) }, uniquingKeysWith: +)
        let q = payload.vocabulary.map { Float(frequencies[$0] ?? 0) }
        let rank = payload.termsByTopic.count
        var projected = [Float](repeating: 1, count: rank)
        if q.contains(where: { $0 > 0 }) {
            for _ in 0..<50 {
                let reconstruction = q.indices.map { t in
                    (0..<rank).reduce(Float(0)) { $0 + projected[$1] * payload.termsByTopic[$1][t] }
                }
                for k in 0..<rank {
                    let numerator = q.indices.reduce(Float(0)) { $0 + payload.termsByTopic[k][$1] * q[$1] }
                    let denominator = q.indices.reduce(Float(1e-9)) { $0 + payload.termsByTopic[k][$1] * reconstruction[$1] }
                    projected[k] *= numerator / denominator
                }
            }
        } else { projected = [Float](repeating: 0, count: rank) }
        func cosine(_ a: [Float], _ b: [Float]) -> Double {
            let dot = zip(a, b).reduce(Double(0)) { $0 + Double($1.0 * $1.1) }
            let an = sqrt(a.reduce(Double(0)) { $0 + Double($1 * $1) })
            let bn = sqrt(b.reduce(Double(0)) { $0 + Double($1 * $1) })
            return an > 0 && bn > 0 ? dot / (an * bn) : 0
        }
        let admittedChests = payload.chests.filter { chest in
            allowedSourceIDs.map { Set(chest.members).isSubset(of: $0) } ?? true
        }
        let scoredChests: [RoomTopicChest] = admittedChests.map { chest in
            let strongest = chest.vector.enumerated().max { left, right in left.element < right.element }?.offset ?? 0
            return RoomTopicChest(chestID: chest.id, score: cosine(projected, chest.vector),
                                  sourceIDs: chest.members, strongestTopic: strongest)
        }
        let ranked = scoredChests.sorted { left, right in
            left.score == right.score ? left.chestID < right.chestID : left.score > right.score
        }
        let labels = (0..<rank).map { k in
            let maxWeight = payload.termsByTopic[k].max() ?? 0
            let useful = payload.vocabulary.indices.filter { payload.termsByTopic[k][$0] > 0 &&
                payload.termsByTopic[k][$0] >= maxWeight * 0.1 }
            let candidates = useful.isEmpty ? Array(payload.vocabulary.indices.prefix(1)) : useful
            return RoomTopicLabel(index: k, labels: candidates.sorted {
                let a = payload.termsByTopic[k][$0], b = payload.termsByTopic[k][$1]
                return a == b ? payload.vocabulary[$0] < payload.vocabulary[$1] : a > b
            }.prefix(5).map { payload.vocabulary[$0] })
        }
        guard try await serving(model) == generation else { throw RoomTopicError.generationMismatch }
        return .init(generation: digest, modelID: model, rank: rank,
                     topics: labels, chests: Array(ranked.prefix(max(0, limit))))
    }
}
