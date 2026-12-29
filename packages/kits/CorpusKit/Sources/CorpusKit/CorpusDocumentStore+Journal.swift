import Foundation
import PersistenceKit

extension CorpusDocumentStore {

    // MARK: - Journal

    internal func journal(
        _ kind: ChangeKind, id: CorpusContentID, revision: Int64,
        digest: String?, now: Date
    ) async throws {
        let seq: Int64
        if let next = nextSeq {
            seq = next
        } else {
            // MAX(seq) via a single descending-ordered row read.
            let rows = try await storage.rowStore.query(
                table: "corpus_content_changes",
                where: nil,
                orderBy: [OrderClause(
                    column: Column(table: "corpus_content_changes", name: "seq"),
                    direction: .descending)],
                limit: 1, offset: nil)
            if let row = rows.first, case let .int(maxSeq)? = row["seq"] {
                seq = maxSeq + 1
            } else {
                seq = 1
            }
        }
        _ = try await storage.rowStore.insert(table: "corpus_content_changes", values: [
            "seq": .int(seq),
            "content_id": .text(id),
            "revision": .int(revision),
            "digest": digest.map { TypedValue.text($0) } ?? .null,
            "kind": .int(kind.rawValue),
            "changed_at": .timestamp(now)
        ])
        nextSeq = seq + 1
    }
}
