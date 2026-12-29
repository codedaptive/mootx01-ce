import Foundation
import IntellectusLib
import SubstrateTypes
import SubstrateLib
import SubstrateKernel
import PersistenceKit

extension BundleStore {

    public func get(id: UUID, asOf: AsOfCoordinate? = nil) async throws -> Chunk? {
        let rows = try await storage.rowStore.query(
            table: "chunks",
            where: .eq(Column(table: "chunks", name: "id"), .uuid(id)),
            orderBy: [],
            limit: 1,
            offset: nil,
            asOf: asOf
        )
        guard let row = rows.first else { return nil }
        return Self.decodeChunk(row)
    }

    public func getMany(ids: [UUID], asOf: AsOfCoordinate? = nil) async throws -> [Chunk] {
        guard !ids.isEmpty else { return [] }
        // Distinct ids, read InList.chunkSize per statement: a longer list
        // exceeds SQLite's bound-variable ceiling in one statement.
        var seen = Set<UUID>()
        let values = ids.filter { seen.insert($0).inserted }.map { TypedValue.uuid($0) }
        var chunks: [Chunk] = []
        for part in InList.chunks(values) {
            let rows = try await storage.rowStore.query(
                table: "chunks",
                where: .in(Column(table: "chunks", name: "id"), Array(part)),
                orderBy: [],
                limit: nil,
                offset: nil,
                asOf: asOf
            )
            chunks += rows.compactMap(Self.decodeChunk)
        }
        return chunks
    }

    public func chunksForSource(_ sourceID: String, asOf: AsOfCoordinate? = nil) async throws -> [Chunk] {
        let rows = try await storage.rowStore.query(
            table: "chunks",
            where: .eq(Column(table: "chunks", name: "source_id"), .text(sourceID)),
            orderBy: [
                OrderClause(
                    column: Column(table: "chunks", name: "start_offset"),
                    direction: .ascending
                )
            ],
            limit: nil,
            offset: nil,
            asOf: asOf
        )
        return rows.compactMap(Self.decodeChunk)
    }

    // asOf not forwarded: RowStore.count has no as-of variant.
    // Count includes all rows regardless of snapshot coordinate.
    public func count(asOf: AsOfCoordinate? = nil) async throws -> Int {
        try await storage.rowStore.count(table: "chunks", where: nil)
    }

    /// Every chunk in stamp order (`hlcOrder`).
    public func allChunks(asOf: AsOfCoordinate? = nil) async throws -> [Chunk] {
        let rows = try await storage.rowStore.query(
            table: "chunks",
            where: nil,
            orderBy: Self.hlcOrder,
            limit: nil,
            offset: nil,
            asOf: asOf
        )
        return rows.compactMap(Self.decodeChunk)
    }
}
