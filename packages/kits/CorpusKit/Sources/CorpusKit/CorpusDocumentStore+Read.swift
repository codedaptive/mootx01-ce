import Foundation
import PersistenceKit

extension CorpusDocumentStore {

    // MARK: - CorpusContentSource (read)

    public func record(for id: CorpusContentID) async throws -> CorpusContentRecord? {
        let rows = try await storage.rowStore.query(
            table: "corpus_documents",
            where: .eq(Column(table: "corpus_documents", name: "content_id"), .text(id)),
            orderBy: [], limit: 1, offset: nil)
        guard let row = rows.first,
              case let .int(revision)? = row["revision"],
              case let .text(digest)? = row["digest"],
              case let .text(text)? = row["text"],
              case let .timestamp(filedAt)? = row["created_at"] else { return nil }
        // dense_text is NULL when not set (existing rows and all puts that
        // did not supply a dense-composition text). nil → effectiveDenseText
        // falls back to text, preserving identical behavior for existing callers.
        let denseText: String?
        if case let .text(dt)? = row["dense_text"] { denseText = dt } else { denseText = nil }
        // created_at is written by the first put only, so it is the document's
        // capture date: the record's filed date (CorpusContentRecord.filedAt).
        return CorpusContentRecord(
            id: id, revision: revision, digest: digest, text: text,
            filedAt: filedAt,
            denseCompositionText: denseText)
    }

    /// Optimized batch fetch using WHERE…IN queries of at most
    /// `InList.chunkSize` ids each. Overrides the protocol default (N serial
    /// reads) for the standalone store path.
    public func records(for ids: [CorpusContentID]) async throws -> [CorpusContentID: CorpusContentRecord] {
        guard !ids.isEmpty else { return [:] }
        // Distinct ids: `queryIn` requires them.
        var seen = Set<CorpusContentID>()
        let distinctIDs = ids.filter { seen.insert($0).inserted }
        let rows = try await storage.rowStore.queryIn(
            table: "corpus_documents",
            column: Column(table: "corpus_documents", name: "content_id"),
            values: distinctIDs.map { .text($0) })
        var result: [CorpusContentID: CorpusContentRecord] = [:]
        for row in rows {
            guard case let .text(contentID)? = row["content_id"],
                  case let .int(revision)? = row["revision"],
                  case let .text(digest)? = row["digest"],
                  case let .text(text)? = row["text"],
                  case let .timestamp(filedAt)? = row["created_at"] else { continue }
            let denseText: String?
            if case let .text(dt)? = row["dense_text"] { denseText = dt } else { denseText = nil }
            result[contentID] = CorpusContentRecord(
                id: contentID, revision: revision, digest: digest, text: text,
                filedAt: filedAt,
                denseCompositionText: denseText)
        }
        return result
    }

    public func changes(
        since cursor: String?, limit: Int
    ) async throws -> CorpusContentChangeBatch {
        guard limit > 0 else { return .empty }
        let after: Int64
        if let cursor {
            guard let parsed = Int64(cursor) else {
                throw CorpusKitError.decodingFailure(
                    "corpus content cursor is not a journal sequence: \(cursor)")
            }
            after = parsed
        } else {
            after = 0
        }
        let rows = try await storage.rowStore.query(
            table: "corpus_content_changes",
            where: .gt(Column(table: "corpus_content_changes", name: "seq"), .int(after)),
            orderBy: [OrderClause(column: Column(table: "corpus_content_changes", name: "seq"))],
            limit: limit, offset: nil)
        var changes: [CorpusContentChange] = []
        var lastSeq = after
        for row in rows {
            guard case let .int(seq)? = row["seq"],
                  case let .text(contentID)? = row["content_id"],
                  case let .int(revision)? = row["revision"],
                  case let .int(kindRaw)? = row["kind"],
                  let kind = ChangeKind(rawValue: kindRaw) else { continue }
            lastSeq = seq
            switch kind {
            case .upsert:
                guard case let .text(digest)? = row["digest"] else { continue }
                changes.append(.upsert(id: contentID, revision: revision, digest: digest))
            case .remove:
                changes.append(.remove(id: contentID, revision: revision))
            }
        }
        return CorpusContentChangeBatch(
            changes: changes,
            nextCursor: changes.isEmpty ? nil : String(lastSeq))
    }

    public func activeContentIDs() async throws -> [CorpusContentID] {
        let rows = try await storage.rowStore.query(
            table: "corpus_documents", where: nil, orderBy: [], limit: nil, offset: nil)
        return rows.compactMap { row in
            if case let .text(id)? = row["content_id"] { return id }
            return nil
        }.sorted()
    }
}
