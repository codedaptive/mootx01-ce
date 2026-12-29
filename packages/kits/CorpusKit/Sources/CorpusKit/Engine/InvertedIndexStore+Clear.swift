import Foundation
import MootProductIdentity
import OSLog
import PersistenceKit

private let logger = Logger(subsystem: MootProductIdentity.Logging.subsystem, category: "CorpusKit.InvertedIndexStore")

extension InvertedIndexStore {

    public func remove(itemID: String) async throws {
        try await index(itemID: itemID, tokens: [])
    }

    static func deleteRows(
        itemID: String, rows: any RowStore
    ) async throws {
        _ = try await rows.delete(
            table: "iix_termfreqs",
            where: .eq(Column(table: "iix_termfreqs", name: "item_id"), .text(itemID))
        )
        _ = try await rows.delete(
            table: "iix_doclens",
            where: .eq(Column(table: "iix_doclens", name: "item_id"), .text(itemID))
        )
    }

    private func resetResidentAfterClear() {
        if resident != nil {
            residentMemoryLedger.release(owner: ledgerOwner, key: Self.ledgerKey)
        } else {
            guard coldBuildDone, residency != .nonResident(.diskBacked) else { return }
            // A refused cold build leaves no reservation, so even an empty index needs a grant.
            guard reserve(bytes: BM25ResidentIndex.footprint(postings: 0, distinctTerms: 0, documents: 0)) else {
                // Queued stores rely on the rebuild duty rather than retrying on query.
                dropResident(refused: true)
                return
            }
        }
        resident = BM25ResidentIndex(termFreqs: [:], docLengths: [:])
        dropPending = false
        residency = .resident
    }

    /// Clear all indexed documents and reset the index when this is the only writer.
    public func deleteAll() async throws {
        await beginWrites()
        do {
            try await storage.transaction(isolation: .serializable) { txn in
                _ = try await txn.rowStore.delete(table: "iix_termfreqs", where: .isTrue)
                _ = try await txn.rowStore.delete(table: "iix_doclens", where: .isTrue)
            }
            if let token = asideLog?.token { closeAside(token: token) }
            if openWrites == 1 {
                counts = .zero
                resetResidentAfterClear()
            } else {
                counts = nil
                dropResident(refused: false)
            }
            finishWrites()
        } catch {
            abandonWrites()
            throw error
        }
        logger.info("InvertedIndexStore: deleteAll cleared all term-freq + doc-len rows")
    }

    // MARK: - Accessors

    /// Number of indexed documents. Queries the durable table directly.
    public func documentCount() async throws -> Int {
        let rows = try await storage.rowStore.query(
            table: "iix_doclens", where: nil)
        return rows.count
    }
}
