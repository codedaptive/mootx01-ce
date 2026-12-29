import CorpusKit
import Foundation
import PersistenceKit
import SubstrateML
import SynapseKit

/// One independent coordinate space per room. The basis and chest vectors are
/// written to the shadow generation, then the registry flips only after a
/// second source-cohort check. A read refuses the entire old basis if any
/// member has moved, changed, disappeared or become private.
public actor RoomTopicStore {
    private let storage: any Storage
    let vectors: VectorStore
    let basis: BasisStore
    public init(storage: any Storage, vectorStore: VectorStore) {
        self.storage = storage; self.vectors = vectorStore; self.basis = BasisStore(storage: storage)
    }
    public static func modelID(roomID: String) throws -> String {
        guard let uuid = UUID(uuidString: roomID) else { throw RoomTopicError.invalidRoomID }
        return ScopedModelID(model: "nmf-v1", scope: .room(uuid.uuidString.lowercased())).rawValue
    }
    func serving(_ model: String) async throws -> Int64 {
        let rows = try await storage.rowStore.query(table: "vector_generations",
            where: .eq(Column(table: "vector_generations", name: "model_id"), .text(model)),
            orderBy: [], limit: 1, offset: nil)
        if let row = rows.first, case let .int(value)? = row["serving_generation"] { return value }
        return 0
    }
    func load(_ model: String, _ generation: Int64) async throws -> (TopicBasis, String)? {
        guard generation > 0, let row = try await basis.load(modelID: "\(model)@\(generation)",
            modelVersion: "1.1.0") else { return nil }
        return (try JSONDecoder().decode(TopicBasis.self, from: row.basis),
                CorpusContentDigest.digest(row.basis))
    }
    func report(_ count: Int, _ old: String?, _ reason: String) -> RoomTopicBuildReport {
        .init(requested: count, covered: 0, oldGeneration: old, newGeneration: nil,
              completed: false, reason: reason, rank: 0, iterations: 0, reconstructionError: 0)
    }
}
