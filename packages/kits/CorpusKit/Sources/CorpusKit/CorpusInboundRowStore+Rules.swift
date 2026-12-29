import Foundation
import PersistenceKit
import SubstrateTypes

extension CorpusInboundRowStore {
    /// Rule 1 on `rows`: the id form, lifecycle, write-once, source, erasure scrub, then `write`.
    /// Lifecycle reads use the actual transaction's rows and the wrapped storage's
    /// identity, so they share the write's snapshot and the engine's registration.
    static func writeChunk(
        _ values: [String: TypedValue], rows: any RowStore, storage: any Storage,
        write: @Sendable (any RowStore, [String: TypedValue]) async throws -> RowHandle
    ) async throws -> RowHandle {
        // First, before anything is read: an id that is not a key (`uuidKey`)
        // is refused. Forwarded, a braced, simple or `urn:uuid:` text would be
        // stored in `chunks.id`, and every later read of that column would
        // throw `corruptStoredValue`.
        guard let key = uuidKey(values["id"]) else {
            throw StorageError.constraintViolation(
                detail: "chunks: inbound row refused: id is "
                    + "\(values["id"]?.typeDescription ?? "absent"), not a UUID or its canonical text")
        }
        _ = try await CorpusSyncEngineStateStore.initializedKinds(
            in: rows, storage: storage, duringInbound: true)
        let held = try await rows.query(
            table: "chunks", where: CorpusErasureStore.keyPredicate(key, table: "chunks"),
            orderBy: [], limit: 1, offset: nil)
        if !held.isEmpty { return RowHandle(table: "chunks", key: key) }
        // After write-once, so the `{id}`-only update of a held chunk stays a
        // no-op. A chunk not held must name its source as text: a NULL would
        // reach the NOT NULL column as the backend's own error, and an integer
        // or blob would be stored (TEXT affinity coerces it) without the
        // erasure lookup, which keys on the text. Refused before any write.
        guard case let .text(sourceID)? = values["source_id"] else {
            throw StorageError.constraintViolation(
                detail: "chunks: inbound row refused: source_id is "
                    + "\(values["source_id"]?.typeDescription ?? "absent"), not text")
        }
        // The key is written as the typed UUID whatever spelling was sent, so
        // storage holds one encoding of it and the typed key lookups of
        // write-once and the bounded scrub always match it. A text spelling
        // stored as sent would not match: a second spelling of the same UUID
        // would pass write-once, and a mixed-case one would escape the scrub.
        var admitted = values
        admitted["id"] = .uuid(key)
        if let erasure = try await CorpusErasureStore.heldStamp(sourceID: sourceID, rows: rows) {
            let covered = CorpusErasureStore.fullWidthStamp(values).map { $0 <= erasure } ?? true
            if covered {
                admitted["text"] = .text("")
                admitted["content_hash"] = .null
            }
        }
        return try await write(rows, admitted)
    }

    /// The source and stamp of an inbound `corpus_erasures` row, refused with
    /// `StorageError.constraintViolation` (nothing written) when:
    /// - `source_id` is missing or not text;
    /// - a stamp column is missing or not an int, or `logical_count` or
    ///   `node_id` does not fit Int32;
    /// - `id` is missing, or is not `erasureUUID(for: source_id, stamp:)` as a typed
    ///   UUID or as its canonical text in any mix of case (`uuidKey`). A row
    ///   under any other key or spelling is not this source's erasure fact,
    ///   and storing it under the derived key would accept a row the sender
    ///   never held.
    /// An accepted row is stored under the typed key (`CorpusErasureStore.merge`).
    static func inboundErasure(_ values: [String: TypedValue]) throws -> InboundErasure {
        guard case let .text(sourceID)? = values["source_id"] else {
            throw refusal("source_id is \(values["source_id"]?.typeDescription ?? "absent"), not text")
        }
        guard let stamp = CorpusErasureStore.fullWidthStamp(values) else {
            throw refusal("the stamp columns physical_time, logical_count, node_id must be integers, "
                          + "the last two within Int32")
        }
        let expected = CorpusErasureStore.erasureUUID(for: sourceID, stamp: stamp)
        guard uuidKey(values["id"]) == expected else {
            throw refusal("id is not erasureUUID(source_id, own stamp) \(expected.uuidString)")
        }
        return InboundErasure(sourceID: sourceID, stamp: stamp)
    }

    /// The refusal of an inbound `corpus_erasures` row.
    private static func refusal(_ reason: String) -> StorageError {
        .constraintViolation(detail: "\(CorpusErasureStore.tableName): inbound row refused: \(reason)")
    }

    /// Append the immutable fact, fold the source frontier, then scrub its
    /// covered chunks and recompute its root. Returns the folded frontier.
    static func writeErasure(_ erasure: InboundErasure, rows: any RowStore) async throws -> HLC {
        let stored = try await CorpusErasureStore.merge(
            sourceID: erasure.sourceID, stamp: erasure.stamp, rows: rows, sync: true)
        _ = try await BundleStore.scrubCovered(sourceID: erasure.sourceID, coveredBy: stored, rows: rows)
        return stored
    }

    /// A row key sent as `.uuid`, or as text in the canonical 36-character
    /// hyphenated form in any mix of upper and lower case
    /// (`CorpusErasureStore.canonicalUUID`). Braced, simple and `urn:uuid:`
    /// text is not a key: a chunk (rule 1a) or an erasure row (rule 2) so
    /// keyed is refused. An accepted key is written typed, never as the text
    /// sent. The Rust seam reads the same forms.
    private static func uuidKey(_ value: TypedValue?) -> UUID? {
        switch value {
        case .uuid(let id)?: return id
        case .text(let text)?: return CorpusErasureStore.canonicalUUID(text)
        default: return nil
        }
    }
}
