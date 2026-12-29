import Foundation
import PersistenceKit

extension CorpusDocumentStore {

    // MARK: - CorpusContentStore (mutation)

    @discardableResult
    public func put(
        _ text: String, id: CorpusContentID, now: Date
    ) async throws -> CorpusContentRecord {
        try await put(text, denseCompositionText: nil, id: id, now: now)
    }

    /// Insert or update canonical content with an optional dense-composition
    /// text for the float vector lane. The `denseCompositionText` is stored
    /// in `corpus_documents.dense_text` (NULL when nil) and returned in every
    /// subsequent `record(for:)` call so the engine can recompose the dense
    /// vector on any retrain or reindex without external input.
    ///
    /// Idempotence: if BOTH `text` AND `denseCompositionText` are unchanged
    /// from the persisted row, the call is a no-op (same record, no revision
    /// bump, no journal entry). A change to either bumps the revision.
    @discardableResult
    public func put(
        _ text: String, denseCompositionText: String?,
        id: CorpusContentID, now: Date
    ) async throws -> CorpusContentRecord {
        let digest = CorpusContentDigest.digest(text)
        if let existing = try await record(for: id) {
            // Idempotence anchor: both lexical text (same digest) AND dense
            // text must match for a no-op. A changed dense text without a
            // changed lexical text still bumps the revision — the dense
            // vector must be recomposed and the coverage row invalidated.
            if existing.digest == digest,
               existing.denseCompositionText == denseCompositionText {
                return existing
            }
            let bumped = CorpusContentRecord(
                id: id, revision: existing.revision + 1, digest: digest, text: text,
                filedAt: existing.filedAt,
                denseCompositionText: denseCompositionText)
            _ = try await storage.rowStore.update(
                table: "corpus_documents",
                values: [
                    "revision": .int(bumped.revision),
                    "digest": .text(digest),
                    "text": .text(text),
                    "dense_text": denseCompositionText.map { .text($0) } ?? .null,
                    "updated_at": .timestamp(now)
                ],
                where: .eq(Column(table: "corpus_documents", name: "content_id"), .text(id)))
            try await journal(.upsert, id: id, revision: bumped.revision, digest: digest, now: now)
            return bumped
        }
        let fresh = CorpusContentRecord(
            id: id, revision: 1, digest: digest, text: text,
            filedAt: now,
            denseCompositionText: denseCompositionText)
        _ = try await storage.rowStore.insert(table: "corpus_documents", values: [
            "content_id": .text(id),
            "revision": .int(fresh.revision),
            "digest": .text(digest),
            "text": .text(text),
            "dense_text": denseCompositionText.map { .text($0) } ?? .null,
            "created_at": .timestamp(now),
            "updated_at": .timestamp(now)
        ])
        try await journal(.upsert, id: id, revision: fresh.revision, digest: digest, now: now)
        // Answer with the row as the backend stored it: the backend keeps
        // `created_at` at its own timestamp precision, and a record returned here
        // must equal the one every later read (and so every identical re-put)
        // returns, or the filed date would differ between the two.
        return try await record(for: id) ?? fresh
    }

    public func remove(id: CorpusContentID, now: Date) async throws {
        guard let existing = try await record(for: id) else { return }
        _ = try await storage.rowStore.delete(
            table: "corpus_documents",
            where: .eq(Column(table: "corpus_documents", name: "content_id"), .text(id)))
        try await journal(.remove, id: id, revision: existing.revision, digest: nil, now: now)
    }
}
