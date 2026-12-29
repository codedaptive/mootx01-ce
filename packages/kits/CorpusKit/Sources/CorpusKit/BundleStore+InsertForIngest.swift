import Foundation
import IntellectusLib
import SubstrateTypes
import SubstrateLib
import SubstrateKernel
import PersistenceKit

extension BundleStore {

    /// Ingest derives state only from new canonical rows, or held canonical rows
    /// explicitly reactivated after soft removal. Submitted text never overwrites a
    /// held scrubbed row, and duplicates in a live incarnation do no derived work.
    func insertForIngest(_ chunks: [Chunk], now: Date, rows: any RowStore) async throws
        -> (inserted: [Chunk], indexed: [Chunk]) {
        guard let source = chunks.first?.sourceID else { return ([], []) }
        let removed = try await rows.query(
            table: "removed_sources", where: .eq(Column(table: "removed_sources", name: "source_id"), .text(source)),
            orderBy: [], limit: 1, offset: nil)
        let inserted = try await insert(chunks, now: now, into: rows)
        let frontier = try await CorpusErasureStore.heldStamp(sourceID: source, rows: rows)
        if let frontier { _ = try await Self.scrubCovered(sourceID: source, coveredBy: frontier, rows: rows) }
        let keys = removed.isEmpty ? inserted.map(\.id) : chunks.map(\.id)
        var indexed: [Chunk] = []
        for part in InList.chunks(Set(keys).sorted { $0.uuidString < $1.uuidString }.map(TypedValue.uuid)) {
            let held = try await rows.query(table: "chunks",
                where: .in(Column(table: "chunks", name: "id"), Array(part)),
                orderBy: Self.hlcOrder, limit: nil, offset: nil)
            for row in held {
                if let frontier, CorpusErasureStore.fullWidthStamp(row.values).map({ $0 <= frontier }) ?? true { continue }
                if row["text"] == .text("") && Self.isNullValue(row["content_hash"]) { continue }
                if let chunk = Self.decodeChunk(row) { indexed.append(chunk) }
            }
        }
        let byID = Dictionary(uniqueKeysWithValues: indexed.map { ($0.id, $0) })
        var seen = Set<UUID>()
        indexed = chunks.compactMap { seen.insert($0.id).inserted ? byID[$0.id] : nil }
        let newIDs = Set(inserted.map(\.id))
        return (indexed.filter { newIDs.contains($0.id) }, indexed)
    }
}
