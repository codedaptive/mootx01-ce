import CorpusKit
import Foundation
import PersistenceKit
import SynapseKit

/// A wing has a distinct VectorStore model identity and a basis for each numeric
/// serving generation. The latter preserves the old query basis throughout a
/// shadow rebuild and after cancellation; only the vector registry flips serve.
public actor ScopedLSAIndex {
    /// Bounds the full document-by-term matrix of one wing build: 2,000,000
    /// cells is 8 MB of float32. The Rust port uses the same value
    /// (`SCOPED_LSA_MAX_CELLS`), so both ports build or refuse the same wing.
    /// A test may bind a smaller budget for its own task tree through
    /// `maxCellsForTests`; production builds always use this value.
    public static let maxCells = 2_000_000

    let basis: BasisStore
    let vectors: VectorStore
    let coverage: CorpusProviderCoverageStore
    let counts: CorpusProviderCountsStore
    let storage: any Storage

    public init(storage: any Storage, vectorStore: VectorStore) {
        self.storage = storage
        self.vectors = vectorStore
        self.basis = BasisStore(storage: storage)
        self.coverage = CorpusProviderCoverageStore(storage: storage)
        self.counts = CorpusProviderCountsStore(storage: storage)
    }

    public static func modelID(wingID: String) throws -> String {
        guard let uuid = UUID(uuidString: wingID) else { throw ScopedLSAError.invalidWingID }
        return ScopedModelID(model: "lsa-v1", scope: .wing(uuid.uuidString.lowercased())).rawValue
    }

    func servingGeneration(_ modelID: String) async throws -> Int64 {
        let rows = try await storage.rowStore.query(
            table: "vector_generations",
            where: .eq(Column(table: "vector_generations", name: "model_id"), .text(modelID)),
            orderBy: [], limit: 1, offset: nil)
        if let row = rows.first, case let .int(g)? = row["serving_generation"] { return g }
        return 0
    }

    func basisKey(_ modelID: String, _ generation: Int64) -> String {
        "\(modelID)@\(generation)"
    }
}
