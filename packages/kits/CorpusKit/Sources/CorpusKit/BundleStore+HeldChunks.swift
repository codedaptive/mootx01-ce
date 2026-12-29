import Foundation
import IntellectusLib
import SubstrateTypes
import SubstrateLib
import SubstrateKernel
import PersistenceKit

extension BundleStore {

    /// The greatest full-width stamp among `sourceID`'s chunk rows on `rows`,
    /// nil when it holds none with a readable stamp. A row whose stamp columns
    /// cannot be read (`CorpusErasureStore.fullWidthStamp` nil) has no stamp
    /// to contribute; the bounded scrub covers it regardless.
    /// `Corpus.expunge(sourceID:now:)` raises the chunk clock to this before
    /// it mints the erasure stamp.
    static func greatestStamp(sourceID: String, rows: any RowStore) async throws -> HLC? {
        let held = try await rows.query(
            table: "chunks",
            where: .eq(Column(table: "chunks", name: "source_id"), .text(sourceID)),
            orderBy: [], limit: nil, offset: nil,
            columns: ["physical_time", "logical_count", "node_id"])
        return held.compactMap { CorpusErasureStore.fullWidthStamp($0.values) }.max()
    }

    /// The ids of every `chunks` row of `sourceID` on `rows`, whatever device
    /// stamped it and whether or not an erasure covers it.
    /// `Corpus.expunge(sourceID:now:)` drops the queued outbound payloads of
    /// these keys. A key reads back as the typed UUID every chunk writer
    /// stores; a key held as text in the canonical form is parsed, and a
    /// value that is neither names no outbox row key and is skipped.
    static func heldChunkIDs(sourceID: String, rows: any RowStore) async throws -> [UUID] {
        let held = try await rows.query(
            table: "chunks",
            where: .eq(Column(table: "chunks", name: "source_id"), .text(sourceID)),
            orderBy: [], limit: nil, offset: nil,
            columns: ["id"])
        return held.compactMap { row in
            switch row["id"] {
            case .uuid(let id): return id
            case .text(let text): return UUID(uuidString: text)
            default: return nil
            }
        }
    }
}
