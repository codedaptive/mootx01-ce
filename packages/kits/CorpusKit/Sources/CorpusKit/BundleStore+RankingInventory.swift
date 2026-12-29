import Foundation
import IntellectusLib
import SubstrateTypes
import SubstrateLib
import SubstrateKernel
import PersistenceKit

extension BundleStore {

    /// Read at most `limit` chunk bodies while excluding recall-suppressed sources.
    ///
    /// Reads canonical erasure admission before paging in total stamp order.
    /// Covered rows and suppressed sources are excluded before the budget limit,
    /// so neither can consume a training slot.
    public func activeChunks(limit: Int, excludingSourceIDs removed: Set<String>) async throws -> [Chunk] {
        guard limit > 0 else { return [] }
        let allowed = try await allowedRankingIDs()
        let pageSize = max(limit, InList.chunkSize)
        var kept: [Chunk] = []
        var offset = 0
        while kept.count < limit {
            let page = try await storage.rowStore.query(
                table: "chunks", where: nil, orderBy: Self.hlcOrder,
                limit: pageSize, offset: offset, asOf: nil)
            for row in page {
                guard let chunk = Self.decodeChunk(row), allowed.contains(chunk.id), !removed.contains(chunk.sourceID) else { continue }
                kept.append(chunk)
                if kept.count == limit { break }
            }
            if page.count < pageSize { break }
            offset += pageSize
        }
        return kept
    }

    /// Canonical admissibility is read before any ranking cut. Stored stamps are
    /// compared with folded source frontiers; an unreadable covered-source stamp
    /// is covered. Scrubbed rows also stay dark when scrubbed directly by the owner.
    package func allowedRankingIDs() async throws -> Set<UUID> {
        try await storage.transaction(isolation: .serializable) { txn in
            let frontiers = try await Self.erasureFrontiers(rows: txn.rowStore)
            let rows = try await txn.rowStore.query(table: "chunks", where: nil, orderBy: [], limit: nil, offset: nil)
            var allowed = Set<UUID>()
            for row in rows {
                guard let id = Self.decodeRowUUID(row["id"]), case let .text(source)? = row["source_id"] else {
                    throw StorageError.backendUnavailable(reason: "chunks: unreadable canonical identity")
                }
                let erased = frontiers[source].map { frontier in
                    CorpusErasureStore.fullWidthStamp(row.values).map { $0 <= frontier } ?? true
                } ?? false
                if erased || (row["text"] == .text("") && Self.isNullValue(row["content_hash"])) { continue }
                allowed.insert(id)
            }
            return allowed
        }
    }

    /// Ranking and cleanup use the greatest immutable erasure stamp per source.
    static func erasureFrontiers(rows: any RowStore) async throws -> [String: HLC] {
        let facts = try await rows.query(
            table: CorpusErasureStore.tableName, where: nil, orderBy: [], limit: nil, offset: nil)
        var frontiers: [String: HLC] = [:]
        for row in facts {
            let fact = try CorpusErasureStore.storedFact(row)
            frontiers[fact.sourceID] = max(frontiers[fact.sourceID] ?? fact.stamp, fact.stamp)
        }
        return frontiers
    }

    /// Compute covered keys from canonical stamps on the supplied row store.
    /// Called inside an erasure's transaction and by open-time cleanup of owed erasures.
    static func coveredChunkIDs(sourceID: String, coveredBy stamp: HLC, rows: any RowStore) async throws -> [UUID] {
        let held = try await rows.query(
            table: "chunks", where: .eq(Column(table: "chunks", name: "source_id"), .text(sourceID)),
            orderBy: [], limit: nil, offset: nil,
            columns: ["id", "physical_time", "logical_count", "node_id"])
        return try held.compactMap { row in
            guard CorpusErasureStore.fullWidthStamp(row.values).map({ $0 <= stamp }) ?? true else { return nil }
            guard let id = decodeRowUUID(row["id"]) else {
                throw StorageError.backendUnavailable(reason: "chunks: unreadable covered key")
            }
            return id
        }.sorted { $0.uuidString < $1.uuidString }
    }
}
