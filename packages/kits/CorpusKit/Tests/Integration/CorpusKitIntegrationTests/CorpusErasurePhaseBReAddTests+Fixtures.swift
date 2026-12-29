import ConvergenceKit
import ConvergenceKitFederation
import CorpusKitTestSupport
import Foundation
import PersistenceKit
import PersistenceKitSQLite
import SubstrateTypes
import Testing

@testable import CorpusKit

extension CorpusErasurePhaseBReAddTests {
    // `sourceS`, `textS`, `tIngest`, `tExpunge` and `tReingest` come from CorpusKitTestSupport.

    // MARK: - Delivery and shipping

    /// Deliver one inbound row through the CorpusKit inbound seam, as an engine's
    /// `upsertSync` on `id` does.
    func deliver(_ table: String, _ values: [String: TypedValue], to storage: any Storage) async throws {
        let seam = CorpusKitSync.inboundStorage(wrapping: storage)
        _ = try await seam.rowStore.upsertSync(table: table, values: values, conflictColumns: ["id"])
    }

    /// Ship every erasure row `sender` holds to `receiver`, as stored.
    func shipErasures(from sender: Device, to receiver: Device) async throws {
        for row in try await erasureRows(sender.storage) {
            try await deliver("corpus_erasures", row.values, to: receiver.storage)
        }
    }

    // MARK: - Raw reads

    func chunkRows(_ storage: any Storage, source: String) async throws -> [StorageRow] {
        try await storage.rowStore.query(
            table: "chunks",
            where: .eq(Column(table: "chunks", name: "source_id"), .text(source)),
            orderBy: [], limit: nil, offset: nil)
    }

    func erasureRows(_ storage: any Storage) async throws -> [StorageRow] {
        try await storage.rowStore.query(
            table: CorpusErasureStore.tableName, where: nil, orderBy: [], limit: nil, offset: nil)
    }

    func uuidValue(_ value: TypedValue?) -> UUID? {
        switch value {
        case .uuid(let id)?: return id
        case .text(let text)?: return UUID(uuidString: text)
        default: return nil
        }
    }

    func uuidSet(_ rows: [StorageRow]) -> Set<UUID> {
        Set(rows.compactMap { uuidValue($0["id"]) })
    }

    /// The `text` column of a chunk row.
    func rowText(_ row: StorageRow) -> String? {
        if case let .text(text)? = row["text"] { return text }
        return nil
    }

    /// A chunk row whose text the erasure has cleared.
    func isScrubbed(_ row: StorageRow) -> Bool {
        rowText(row) == ""
    }

    /// The recall probe the gates use: a wide limit, so no covered hit hides
    /// behind the cut.
    func recallHits(_ corpus: Corpus, _ query: String) async throws -> [ScoredChunk] {
        try await corpus.recall(query, limit: 20, now: tReingest)
    }

    /// The re-add contract (S-249): the text re-added after an erasure is held under
    /// new ids and carries its text, and the erased rows stay scrubbed.
    func expectReAddTakesNewIdentity(_ device: Device, text: String, oldIDs: Set<UUID>) async throws {
        try await expectReAddTakesNewIdentity(storage: device.storage, text: text, oldIDs: oldIDs)
    }

    /// The same contract over a bare storage, for the import routes that hold no `Device`.
    func expectReAddTakesNewIdentity(storage: any Storage, text: String, oldIDs: Set<UUID>) async throws {
        let rows = try await chunkRows(storage, source: sourceS)
        let fresh = rows.filter { rowText($0) == text }
        #expect(!fresh.isEmpty, "the re-added text has no chunk row that carries its text")
        #expect(uuidSet(fresh).isDisjoint(with: oldIDs), "the re-added text reused an erased chunk id")
        for row in rows {
            guard let id = uuidValue(row["id"]), oldIDs.contains(id) else { continue }
            #expect(isScrubbed(row), "an erased chunk row was overwritten by the re-add")
        }
    }
}
