import Foundation
import PersistenceKit
import PersistenceKitSQLite

extension InvertedIndexStore {
    func mergeShard(
        url: URL, items: [(itemID: String, tf: [String: Int], docLen: Int)], using storage: SQLiteStorage
    ) async throws {
        guard !items.isEmpty else { return }
        await beginWrites()
        do {
            var changes = [KeywordPostingsChange]()
            var added = Set<String>()
            var removed = [String: [TypedValue]]()
            var seen = Set<String>()
            for item in items where seen.insert(item.itemID).inserted {
                let prior = try await Self.priorTerms(itemID: item.itemID, rows: storage.rowStore)
                let oldLength = try await Self.priorLength(itemID: item.itemID, rows: storage.rowStore)
                let next = Set(item.tf.keys)
                let delta = try await Self.countsDelta(itemID: item.itemID, prior: Set(prior), oldLength: oldLength,
                                                       next: next, length: item.docLen, rows: storage.rowStore,
                                                       added: added, removed: removed)
                added.formUnion(next)
                for term in prior where !next.contains(term) {
                    removed[term, default: []].append(.text(item.itemID))
                }
                changes.append(KeywordPostingsChange(itemID: item.itemID, termFrequencies: item.tf,
                                                     length: item.docLen, priorTerms: prior, countsDelta: delta))
            }
            let admittedKeys = seen.sorted().map { key in
                "'" + key.replacingOccurrences(of: "'", with: "''") + "'"
            }.joined(separator: ",")
            try await storage.mergeShard(url: url, copySQL: [
                "DELETE FROM iix_termfreqs WHERE item_id IN (\(admittedKeys))",
                """
                INSERT OR REPLACE INTO iix_termfreqs (term, item_id, freq)
                  SELECT term, item_id, freq FROM shard.iix_termfreqs
                  WHERE item_id IN (\(admittedKeys))
                  ORDER BY term, item_id
                """,
                """
                INSERT OR REPLACE INTO iix_doclens (item_id, length)
                  SELECT item_id, length FROM shard.iix_doclens
                  WHERE item_id IN (\(admittedKeys))
                  ORDER BY item_id
                """
            ])
            commitWrites(changes)
        } catch {
            abandonWrites()
            throw error
        }
    }
}
