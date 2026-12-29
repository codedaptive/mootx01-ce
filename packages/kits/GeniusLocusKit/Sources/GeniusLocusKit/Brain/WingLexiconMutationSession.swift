import CorpusKit
import CorpusKitProviders
import Foundation
import LocusKit
import PersistenceKit
import SubstrateTypes

/// Collects one transaction's wing-lexicon changes, then folds each wing once.
/// The wing is resolved when the row is written, so a later node move in the
/// same transaction cannot change which wing an earlier change belongs to.
actor WingLexiconMutationSession: DrawerSourceMutationSession {
    private let store: WingLexiconStore
    /// Per wing id, the changes in arrival order.
    private var changes: [String: [WingLexiconChange]] = [:]

    init(store: WingLexiconStore) { self.store = store }

    func observe(before: StorageRow?, after: StorageRow?, rows: any RowStore, now: Date) async throws {
        func text(_ value: TypedValue?) -> String? {
            switch value { case .text(let s)?: return s; case .uuid(let u)?: return u.uuidString.lowercased(); default: return nil }
        }
        func integer(_ value: TypedValue?) -> Int64 {
            switch value { case .int(let n)?, .bitmap(let n)?: return n; default: return 0 }
        }
        func wing(_ source: StorageRow?) async throws -> String? {
            var id = text(source?["parent_node_id"]), seen: Set<String> = []
            while let key = id, let uuid = UUID(uuidString: key), seen.insert(key.lowercased()).inserted {
                let node = try await rows.query(table: "nodes", where: .idEq(Column(table: "nodes", name: "id"), uuid),
                    orderBy: [], limit: 1, offset: nil).first
                guard let node else { return nil }
                if integer(node["depth"]) == 1 { return uuid.uuidString.lowercased() }
                id = text(node["parent_id"])
            }
            return nil
        }
        func document(_ source: StorageRow?) -> WingLexiconDocument? {
            guard let source, source["tombstonedAt"] == nil || source["tombstonedAt"] == .null,
                let id = text(source["id"]), let content = text(source["content"]) else { return nil }
            let bits = integer(source["adjectiveBitmap"]), state = bits & 63, sensitivity = (bits >> 6) & 63
            guard state <= 3, sensitivity == 0 || sensitivity == 16 else { return nil }
            return .init(id: id, revision: 1, digest: CorpusContentDigest.digest(content), text: content,
                rawState: state, rawSensitivity: sensitivity)
        }
        guard let sourceID = text(after?["id"]) ?? text(before?["id"]) else { return }
        let oldWing = try await wing(before), newWing = try await wing(after)
        let old = document(before), new = document(after)
        for wingID in Set([oldWing, newWing].compactMap { $0 }).sorted() {
            changes[wingID, default: []].append(WingLexiconChange(sourceID: sourceID,
                previous: oldWing == wingID ? old : nil, current: newWing == wingID ? new : nil))
        }
    }

    /// One `foldMutations` per wing, in sorted wing order.
    func finish(rows: any RowStore, now: Date) async throws {
        for wingID in changes.keys.sorted() {
            try await store.foldMutations(wingID: wingID, changes: changes[wingID] ?? [], now: now, into: rows)
        }
    }
}
