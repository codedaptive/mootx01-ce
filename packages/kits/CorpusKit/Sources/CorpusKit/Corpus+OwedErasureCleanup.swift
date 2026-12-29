import Foundation
import PersistenceKit
import SynapseKit

extension Corpus {
    /// Probe only sources named by erasure facts and both ports' UUID spellings
    /// for covered chunks. A later ingest of the same source stays live.
    /// Undecodable vectors rows of covered chunks are deleted in the same serializable
    /// transaction as the `vectorPositions` read, so that read never meets a row it
    /// cannot decode; the count is logged when above zero. When nothing is covered,
    /// the early return skips the transaction.
    func owedErasureCleanup(rows: any RowStore) async throws -> (
        covered: [UUID], bm25: [String], vectors: [(itemID: String, modelID: String)]
    ) {
        var covered: [UUID] = []
        for (source, frontier) in try await BundleStore.erasureFrontiers(rows: rows) {
            covered += try await BundleStore.coveredChunkIDs(sourceID: source, coveredBy: frontier, rows: rows)
        }
        guard !covered.isEmpty else { return ([], [], []) }
        let spellings = Set(covered.flatMap { [$0.uuidString, $0.uuidString.lowercased()] }).sorted()
        let bm25 = try await invertedIndex.indexedItemIDs(among: spellings)

        let models = Set(slots.map { $0.provider.modelID })
        let vectorStore = vectorStore
        let undecodable: Int
        let held: Set<VectorExactKey>
        do {
            (undecodable, held) = try await storage.transaction(isolation: .serializable) { txn in
                let deleted = try await vectorStore.deleteUndecodableVectors(itemIDs: spellings, in: txn.rowStore)
                return (deleted, try await vectorStore.vectorPositions(itemIDs: spellings, in: txn.rowStore))
            }
        } catch let error as SynapseKitError {
            throw StorageError.backendUnavailable(reason: "\(error)")
        }
        if undecodable > 0 {
            corpusLog.info("erasure cleanup: deleted \(undecodable, privacy: .public) undecodable vector rows")
        }
        var owed: [String: Set<String>] = [:]
        for key in held where models.contains(key.modelID) {
            owed[key.itemID, default: []].insert(key.modelID)
        }
        let vectors = owed.flatMap { id, models in models.map { (id, $0) } }
        return (covered.sorted { $0.uuidString < $1.uuidString }, bm25.sorted(), vectors.sorted(by: <))
    }
}
