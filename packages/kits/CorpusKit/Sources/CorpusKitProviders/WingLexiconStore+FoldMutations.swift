import CorpusKit
import CryptoKit
import Foundation
import PersistenceKit
import SubstrateML
import Synchronization

extension WingLexiconStore {
    /// A reference row's comparison fields as `foldMutations` holds them in
    /// memory; a field that did not decode never matches a document.
    private struct StoredReference {
        var revision: Int64?
        var digest: String?
        func matches(_ document: WingLexiconDocument) -> Bool {
            revision == document.revision && digest == document.digest
        }
    }
    /// Ids per `IN` list when `foldMutations` reads or deletes a batch's
    /// references: a whole import's ids in one list would pass SQLite's bound
    /// parameter limit (999 on older builds), so the list is cut in chunks.
    private static let referenceChunk = 500
    private static func referencePredicate(model: String, ids: [String]) -> StoragePredicate {
        .and([
            .eq(Column(table: "corpus_provider_count_references", name: "model_id"), .text(model)),
            .eq(Column(table: "corpus_provider_count_references", name: "model_version"), .text(currentVersion)),
            .in(Column(table: "corpus_provider_count_references", name: "content_id"), ids.map { .text($0) })])
    }

    /// Fold one canonical source transaction's changes to this wing, in
    /// arrival order, into the writer's own transaction rows (no nested
    /// transaction). The counts row is read and decoded once and the batch's
    /// references are read in bounded `IN` chunks; each change then applies the
    /// single-change rules against that in-memory state, so a source written
    /// twice sees its own earlier change. One encode and one save close the
    /// batch. A single change is a batch of one.
    ///
    /// Per change, in order: a change whose current document already matches
    /// its reference is skipped (it writes nothing); the old pairs are
    /// subtracted only when the stored reference matches `previous`; the new
    /// pairs are added when the change can fold. Every pair write goes through
    /// the change's rollback record (the first-seen value of each entry it
    /// wrote), so a failed or work-limited change replays that record to
    /// restore its starting pairs, and restores its count, and records
    /// `revisedSource` / `workLimit`, which every later change sees and so does
    /// not fold. The checkpoint leaves dirty with `pending:<source id>` of the
    /// last change that was not skipped.
    public func foldMutations(wingID: String, changes: [WingLexiconChange], now: Date,
        into rows: any RowStore) async throws {
        let model = try Self.modelID(wingID: wingID)
        guard !changes.isEmpty else { return }
        let key: StoragePredicate = .and([
            .eq(Column(table: "corpus_provider_counts", name: "model_id"), .text(model)),
            .eq(Column(table: "corpus_provider_counts", name: "model_version"), .text(Self.currentVersion))])
        let stored = try await rows.query(table: "corpus_provider_counts", where: key, orderBy: [], limit: 1, offset: nil)
        var state = Checkpoint(generation: nil, membershipRevision: "", dirty: true, reason: nil, pairs: [:])
        var count = 0
        if let row = stored.first {
            if case let .blob(bytes)? = row["counts"] { state = try Self.decodeCheckpoint(bytes) }
            if case let .int(value)? = row["doc_count"] { count = Int(value) }
        }
        // Every id a change can read or write: its source id and its current
        // document's id. A key mapped to nil has no reference row.
        let ids = Set(changes.flatMap { [$0.sourceID] + ($0.current.map { [$0.id] } ?? []) }).sorted()
        var refs: [String: StoredReference?] = Dictionary(uniqueKeysWithValues: ids.map { ($0, nil) })
        for start in stride(from: 0, to: ids.count, by: Self.referenceChunk) {
            let chunk = Array(ids[start..<min(start + Self.referenceChunk, ids.count)])
            for row in try await rows.query(table: "corpus_provider_count_references",
                where: Self.referencePredicate(model: model, ids: chunk), orderBy: [], limit: nil, offset: nil) {
                guard case let .text(id)? = row["content_id"] else { continue }
                var reference = StoredReference(revision: nil, digest: nil)
                if case let .int(revision)? = row["revision"] { reference.revision = revision }
                if case let .text(digest)? = row["digest"] { reference.digest = digest }
                refs[id] = .some(reference)
            }
        }
        var touched: Set<String> = []
        var applied = false
        for change in changes {
            let sourceID = change.sourceID
            let reference = refs[sourceID] ?? nil
            let next = change.current.flatMap { Self.admitted($0) ? $0 : nil }
            if let reference, let next, reference.matches(next) { continue }
            applied = true
            var rollback = PairRollback()
            let originalCount = count
            var workLimited = state.reason == "workLimit"
            var canFold = !["revisedSource", "workLimit"].contains(state.reason ?? "")
            do {
                if canFold, let reference {
                    if let previous = change.previous, reference.matches(previous) {
                        var oldPairs: [String: [String: UInt64]] = [:]
                        try Self.addPairs(from: [previous], into: &oldPairs)
                        canFold = rollback.subtract(oldPairs, from: &state.pairs)
                    } else { canFold = false }
                    count = max(0, count - 1)
                }
                if let next, canFold {
                    var delta: [String: [String: UInt64]] = [:]
                    try Self.addPairs(from: [next], into: &delta)
                    try rollback.merge(delta, into: &state.pairs)
                    count += 1
                }
            } catch WingLexiconError.workLimit {
                canFold = false; workLimited = true
            }
            WingLexiconFoldProbe.current?.record(rollback.entries)
            // Discard an incomplete delta by replaying the rollback record, while
            // retaining the canonical source write. Removing its reference forces
            // a complete rebuild before reuse.
            if !canFold { rollback.restore(&state.pairs); count = originalCount }
            state.dirty = true
            state.reason = workLimited ? "workLimit" : (canFold ? "sourceMutation" : "revisedSource")
            state.membershipRevision = "pending:" + sourceID
            refs[sourceID] = .some(nil)
            touched.insert(sourceID)
            if let next, canFold {
                refs[next.id] = .some(StoredReference(revision: next.revision, digest: next.digest))
                touched.insert(next.id)
            }
        }
        guard applied else { return }
        // Write once: drop every touched reference, then write back the ones the
        // batch left folded (each carries this batch's `now`, as a per-change
        // upsert would).
        let written = touched.sorted()
        for start in stride(from: 0, to: written.count, by: Self.referenceChunk) {
            let chunk = Array(written[start..<min(start + Self.referenceChunk, written.count)])
            _ = try await rows.delete(table: "corpus_provider_count_references",
                where: Self.referencePredicate(model: model, ids: chunk))
        }
        for id in written {
            guard case let reference?? = refs[id], let revision = reference.revision,
                  let digest = reference.digest else { continue }
            try await counts.upsertReference(.init(modelID: model, modelVersion: Self.currentVersion,
                contentID: id, revision: revision, digest: digest, updatedAt: now), into: rows)
        }
        try await save(state, modelID: model, covered: count, now: now, into: rows)
    }
}
