// WingLexiconFoldBatchTests fixtures shared by the split files of the suite declared in WingLexiconFoldBatchTests.swift.
// Past 150 lines: the setup for WingLexiconFoldBatchTests's tests; one file keeps the helpers its tests share.

import CorpusKit
import CorpusKitTestSupport
@_spi(Testing) import CorpusKitProviders
import Foundation
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitSQLite
import SQLite3
import Testing

extension WingLexiconFoldBatchTests {
    func prepared() async throws -> (any Storage, WingLexiconStore, URL) {
        let url = TestScratch.directory
            .appendingPathComponent("wing-fold-batch-\(UUID().uuidString).sqlite3")
        let storage = try await runBlockingTestWork {
            try SQLiteStorage(configuration: EstateConfiguration(estateID: UUID(),
                backend: .sqlite(url: url, busyTimeout: 5.0)))
        }
        try await storage.migrate(to: CorpusProviderCountsStore.schemaDeclaration)
        try await storage.migrate(to: WingLexiconStore.payloadSchemaDeclaration)
        return (storage, WingLexiconStore(storage: storage), url)
    }

    /// Close a scratch store and remove its files.
    func discard(_ storage: any Storage, _ url: URL) async {
        await storage.close()
        for suffix in ["", "-wal", "-shm"] {
            try? FileManager.default.removeItem(at: URL(fileURLWithPath: url.path + suffix))
        }
    }

    /// 501 inserts cross WingLexiconStore.referenceChunk = 500 by one id. Built once,
    /// on the serial CPU fixture queue.
    static let bulk: Task<[WingLexiconChange], Error> = Task.detached {
        try await runCPUBoundTestWork {
            (0..<501).map { i in
                let id = "bulk-" + String(repeating: "0", count: 4 - String(i).count) + String(i)
                return WingLexiconChange(sourceID: id, previous: nil, current: WingLexiconDocument(id: id, revision: 1,
                    digest: "bulk-digest-\(i)", text: "bulk anchor term\(i % 37) shared words \(i % 11)",
                    rawState: 0, rawSensitivity: 0))
            }
        }
    }

    /// Run `body` on a fresh scratch store; the store is closed and its files
    /// removed whether the body returns or throws.
    func withScratch(_ body: (any Storage, WingLexiconStore) async throws -> Void) async throws {
        let (storage, store, url) = try await prepared()
        do { try await body(storage, store) } catch { await discard(storage, url); throw error }
        await discard(storage, url)
    }

    /// Run `body` on a fresh InMemory store with `prepared()`'s schema steps.
    func withMemoryStore(_ body: (any Storage, WingLexiconStore) async throws -> Void) async throws {
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        try await storage.migrate(to: CorpusProviderCountsStore.schemaDeclaration)
        try await storage.migrate(to: WingLexiconStore.payloadSchemaDeclaration)
        try await body(storage, WingLexiconStore(storage: storage))
    }

    /// Counts rows sorted by blob, references sorted.
    func snapshot(_ storage: any Storage) async throws -> ([CountsRow], [ReferenceRow]) {
        let counts = try await storage.rowStore.query(table: "corpus_provider_counts", where: nil,
            orderBy: [], limit: nil, offset: nil).map { row -> CountsRow in
            guard case let .blob(blob)? = row["counts"], case let .int(docs)? = row["doc_count"],
                  case let .int(vocab)? = row["vocab_size"] else { Issue.record("counts row shape"); return CountsRow(blob: Data(), docCount: -1, vocabSize: -1) }
            return CountsRow(blob: blob, docCount: docs, vocabSize: vocab)
        }.sorted { $0.blob.lexicographicallyPrecedes($1.blob) }
        let references = try await storage.rowStore.query(table: "corpus_provider_count_references", where: nil,
            orderBy: [], limit: nil, offset: nil).map { row -> ReferenceRow in
            guard case let .text(id)? = row["content_id"], case let .int(revision)? = row["revision"],
                  case let .text(digest)? = row["digest"] else { Issue.record("reference row shape"); return ReferenceRow(contentID: "", revision: -1, digest: "", updatedAt: "") }
            return ReferenceRow(contentID: id, revision: revision, digest: digest,
                                updatedAt: String(describing: row["updated_at"] ?? .null))
        }.sorted()
        return (counts, references)
    }

    // WING-LEXICON-BATCH-FOLD: `foldMutations` folds one source transaction's
    // changes to a wing with one counts decode and one save. The shared vector
    //   packages/kits/CorpusKit/Tests/Conformance/wing_lexicon_fold_v1.json
    // holds the bytes the one-at-a-time fold wrote for the same sequences; the
    // The Rust port asserts against the same file, so both ports write byte-identical blobs.
    struct FoldVector: Decodable {
        struct Document: Decodable {
            struct Repeat: Decodable { let unit: String; let count: Int }
            let id: String, revision: Int64, digest: String, rawState: Int64, rawSensitivity: Int64
            let text: String?
            let `repeat`: Repeat?
            var document: WingLexiconDocument {
                WingLexiconDocument(id: id, revision: revision, digest: digest,
                    text: text ?? String(repeating: `repeat`!.unit, count: `repeat`!.count),
                    rawState: rawState, rawSensitivity: rawSensitivity)
            }
        }
        struct Change: Decodable { let sourceID: String; let previous: Document?; let current: Document? }
        struct Reference: Decodable { let contentID: String; let revision: Int64; let digest: String }
        struct Expected: Decodable { let counts: String; let docCount: Int64; let vocabSize: Int64; let references: [Reference] }
        struct Wing: Decodable {
            let wingID: String; let changes: [Change]; let expected: Expected
            var batch: [WingLexiconChange] {
                changes.map { WingLexiconChange(sourceID: $0.sourceID, previous: $0.previous?.document,
                                                current: $0.current?.document) }
            }
        }
        let now: Double
        let wings: [Wing]

        /// Located from this file (#filePath = …/CorpusKit/Tests/CorpusKitTests/<file>).
        static func load() throws -> FoldVector {
            let url = URL(fileURLWithPath: #filePath).deletingLastPathComponent().deletingLastPathComponent()
                .appendingPathComponent("Conformance/wing_lexicon_fold_v1.json")
            return try JSONDecoder().decode(FoldVector.self, from: Data(contentsOf: url))
        }
    }

    struct ReferenceRow: Equatable, Comparable {
        let contentID: String, revision: Int64, digest: String, updatedAt: String
        /// The fields the shared vector pins (it has no clock column).
        var key: String { "\(contentID)/\(revision)/\(digest)" }
        static func < (a: Self, b: Self) -> Bool { (a.contentID, a.revision, a.digest) < (b.contentID, b.revision, b.digest) }
    }

    struct CountsRow: Equatable { let blob: Data, docCount: Int64, vocabSize: Int64 }

    /// The one-at-a-time fold as it stood before the batch, kept here and in the integration file
    /// WingLexiconFoldBatchSQLiteTests.swift for its on-SQLite test: the
    /// single-change rules applied to an in-memory model of one wing (pairs, count,
    /// reason, membership revision, references), one change at a time.
    struct ReferenceFold {
        var pairs: [String: [String: UInt64]] = [:]
        var count = 0
        var reason: String?
        var membershipRevision = ""
        var written = false
        var refs: [String: (revision: Int64, digest: String)] = [:]

        private struct WorkLimit: Error {}
        private static func admitted(_ d: WingLexiconDocument) -> Bool {
            !d.id.isEmpty && !d.digest.isEmpty && (d.rawState & 0x3f) <= 3 &&
                (d.rawSensitivity == 0 || d.rawSensitivity == 16)
        }
        /// Directed pairs within four tokens either side; a document costing more
        /// than 1,000,000 events is a work limit.
        private static func pairs(of d: WingLexiconDocument) throws -> [String: [String: UInt64]] {
            let terms = defaultKeywordTokens(d.text), n = terms.count
            guard (n < 5 ? n * max(0, n - 1) : n * 8 - 20) <= 1_000_000 else { throw WorkLimit() }
            var out: [String: [String: UInt64]] = [:]
            for center in terms.indices {
                for context in max(0, center - 4)..<min(n, center + 5) where context != center {
                    out[terms[center], default: [:]][terms[context], default: 0] += 1
                }
            }
            return out
        }

        mutating func apply(_ change: WingLexiconChange) {
            let reference = refs[change.sourceID]
            let next = change.current.flatMap { Self.admitted($0) ? $0 : nil }
            if let reference, let next, reference.revision == next.revision, reference.digest == next.digest { return }
            written = true
            let originalPairs = pairs, originalCount = count
            var workLimited = reason == "workLimit"
            var canFold = reason != "revisedSource" && reason != "workLimit"
            do {
                if canFold, let reference {
                    if let previous = change.previous, reference.revision == previous.revision, reference.digest == previous.digest {
                        for (term, contexts) in try Self.pairs(of: previous) {
                            for (context, value) in contexts {
                                guard let existing = pairs[term]?[context], existing >= value else { canFold = false; continue }
                                pairs[term]?[context] = existing == value ? nil : existing - value
                            }
                            if pairs[term]?.isEmpty == true { pairs[term] = nil }
                        }
                    } else { canFold = false }
                    count = max(0, count - 1)
                }
                if let next, canFold {
                    for (term, contexts) in try Self.pairs(of: next) {
                        for (context, value) in contexts { pairs[term, default: [:]][context, default: 0] += value }
                    }
                    count += 1
                }
            } catch { canFold = false; workLimited = true }
            if !canFold { pairs = originalPairs; count = originalCount }
            reason = workLimited ? "workLimit" : (canFold ? "sourceMutation" : "revisedSource")
            membershipRevision = "pending:" + change.sourceID
            refs[change.sourceID] = nil
            if let next, canFold { refs[next.id] = (next.revision, next.digest) }
        }
    }
}
