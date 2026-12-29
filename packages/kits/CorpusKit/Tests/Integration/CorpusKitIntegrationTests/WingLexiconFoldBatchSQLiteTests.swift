import CorpusKit
import CorpusKitProviders
import Foundation
import PersistenceKit
import PersistenceKitSQLite
import Testing
import CorpusKitTestSupport

// WING-LEXICON-BATCH-FOLD: `foldMutations` folds one source transaction's
// changes to a wing with one counts decode and one save. The shared vector
//   packages/kits/CorpusKit/Tests/Conformance/wing_lexicon_fold_v1.json
// holds the bytes the one-at-a-time fold wrote for the same sequences.
// The Rust port asserts against the same file, so both ports write byte-identical blobs.

private struct FoldVector: Decodable {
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

    /// Located from this file (#filePath = …/CorpusKit/Tests/Integration/CorpusKitIntegrationTests/<file>).
    static func load() throws -> FoldVector {
        let url = URL(fileURLWithPath: #filePath).deletingLastPathComponent().deletingLastPathComponent()
            .deletingLastPathComponent()
            .appendingPathComponent("Conformance/wing_lexicon_fold_v1.json")
        return try JSONDecoder().decode(FoldVector.self, from: Data(contentsOf: url))
    }
}

private struct ReferenceRow: Equatable, Comparable {
    let contentID: String, revision: Int64, digest: String, updatedAt: String
    /// The fields the shared vector pins (it has no clock column).
    var key: String { "\(contentID)/\(revision)/\(digest)" }
    static func < (a: Self, b: Self) -> Bool { (a.contentID, a.revision, a.digest) < (b.contentID, b.revision, b.digest) }
}
private struct CountsRow: Equatable { let blob: Data, docCount: Int64, vocabSize: Int64 }

/// The one-at-a-time fold as it stood before the batch; the unit file
/// WingLexiconFoldBatchTests+Batch.swift keeps the same struct for its InMemory test: the
/// single-change rules applied to an in-memory model of one wing (pairs, count,
/// reason, membership revision, references), one change at a time.
private struct ReferenceFold {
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

@Suite("Wing lexicon batch fold on SQLite", .scratchDirectory)
struct WingLexiconFoldBatchSQLiteTests {
    /// 501 inserts cross WingLexiconStore.referenceChunk = 500 by one id. Built once,
    /// on the serial CPU fixture queue.
    private static let bulk: Task<[WingLexiconChange], Error> = Task.detached {
        try await runCPUBoundTestWork {
            (0..<501).map { i in
                let id = "bulk-" + String(repeating: "0", count: 4 - String(i).count) + String(i)
                return WingLexiconChange(sourceID: id, previous: nil, current: WingLexiconDocument(id: id, revision: 1,
                    digest: "bulk-digest-\(i)", text: "bulk anchor term\(i % 37) shared words \(i % 11)",
                    rawState: 0, rawSensitivity: 0))
            }
        }
    }

    private func prepared() async throws -> (any Storage, WingLexiconStore, URL) {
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

    /// Run `body` on a fresh scratch store; the store is closed and its files
    /// removed whether the body returns or throws.
    private func withScratch(_ body: (any Storage, WingLexiconStore) async throws -> Void) async throws {
        let (storage, store, url) = try await prepared()
        do { try await body(storage, store) } catch { await discard(storage, url); throw error }
        await discard(storage, url)
    }

    /// Close a scratch store and remove its files.
    private func discard(_ storage: any Storage, _ url: URL) async {
        await storage.close()
        for suffix in ["", "-wal", "-shm"] {
            try? FileManager.default.removeItem(at: URL(fileURLWithPath: url.path + suffix))
        }
    }

    /// Counts rows sorted by blob, references sorted.
    private func snapshot(_ storage: any Storage) async throws -> ([CountsRow], [ReferenceRow]) {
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

    @Test func oneBatchWritesTheSharedVectorBytesOnSQLite() async throws {
        let vector = try FoldVector.load()
        let now = Date(timeIntervalSince1970: vector.now)
        for wing in vector.wings {
            try await withScratch { storage, store in
                let batch = wing.batch
                try await storage.transaction(isolation: .serializable) { tx in
                    try await store.foldMutations(wingID: wing.wingID, changes: batch, now: now, into: tx.rowStore)
                }
                let (counts, references) = try await snapshot(storage)
                #expect(counts.count == 1)
                #expect(String(decoding: counts.first?.blob ?? Data(), as: UTF8.self) == wing.expected.counts, "\(wing.wingID) blob bytes")
                #expect(counts.first?.docCount == wing.expected.docCount)
                #expect(counts.first?.vocabSize == wing.expected.vocabSize)
                #expect(references.map(\.key) == wing.expected.references.map { "\($0.contentID)/\($0.revision)/\($0.digest)" }.sorted())
            }
        }
    }

    /// One batch against the same changes folded as batches of one in the same
    /// transaction: byte-identical blobs, and references including `updated_at`.
    /// The per-change rules themselves are pinned by the shared vector and by
    /// `ReferenceFold` (`oneBatchEqualsTheReferenceFoldOnSQLite`, below).
    @Test func oneBatchEqualsBatchesOfOne() async throws {
        let (now, fixtureWings) = try await runCPUBoundTestWork {
            let vector = try FoldVector.load()
            return (Date(timeIntervalSince1970: vector.now), vector.wings.map { ($0.wingID, $0.batch) })
        }
        // The vector's three sequences plus 501 inserts into one more wing:
        // one id beyond WingLexiconStore.referenceChunk = 500.
        var wings = fixtureWings
        wings.append(("5d4c3b2a-1f0e-4d9c-8b7a-6f5e4d3c2b1a", try await Self.bulk.value))
        let all = wings
        try await withScratch { reference, referenceStore in
            // Each change as its own batch of one, in arrival order.
            try await reference.transaction(isolation: .serializable) { tx in
                for (wingID, batch) in all {
                    for change in batch {
                        try await referenceStore.foldMutations(wingID: wingID, changes: [change], now: now, into: tx.rowStore)
                    }
                }
            }
            try await withScratch { batched, batchedStore in
                try await batched.transaction(isolation: .serializable) { tx in
                    for (wingID, batch) in all {
                        try await batchedStore.foldMutations(wingID: wingID, changes: batch, now: now, into: tx.rowStore)
                    }
                }
                let (referenceCounts, referenceRefs) = try await snapshot(reference)
                let (batchedCounts, batchedRefs) = try await snapshot(batched)
                #expect(referenceCounts.count == 4)
                #expect(batchedCounts == referenceCounts, "blob bytes, doc count and vocab size per wing")
                #expect(batchedRefs == referenceRefs)
                #expect(batchedRefs.filter { $0.contentID.hasPrefix("bulk-") }.count == 501)
            }
        }
    }

    @Test func oneBatchEqualsTheReferenceFoldOnSQLite() async throws {
        let vector = try FoldVector.load()
        let now = Date(timeIntervalSince1970: vector.now)
        var wings = vector.wings.map { ($0.wingID, $0.batch) }
        wings.append(("5d4c3b2a-1f0e-4d9c-8b7a-6f5e4d3c2b1a", try await Self.bulk.value))
        for (wingID, batch) in wings {
            try await withScratch { storage, store in
                try await storage.transaction(isolation: .serializable) { tx in
                    try await store.foldMutations(wingID: wingID, changes: batch, now: now, into: tx.rowStore)
                }
                var model = ReferenceFold()
                for change in batch { model.apply(change) }
                let (counts, references) = try await snapshot(storage)
                #expect(model.written)
                #expect(counts.count == 1, "\(wingID)")
                let object = try JSONSerialization.jsonObject(with: counts.first?.blob ?? Data())
                let blob = try #require(object as? [String: Any])
                let dirty = blob["dirty"] as? Bool
                let reason = blob["reason"] as? String
                let revision = blob["membershipRevision"] as? String
                let hasGeneration = blob.keys.contains("generation")
                #expect(dirty == true)
                #expect(reason == model.reason, "\(wingID) reason")
                #expect(revision == model.membershipRevision, "\(wingID) revision")
                #expect(!hasGeneration)
                var pairs: [String: [String: UInt64]] = [:]
                for (term, contexts) in blob["pairs"] as? [String: Any] ?? [:] {
                    for (context, value) in contexts as? [String: Any] ?? [:] {
                        pairs[term, default: [:]][context] = (value as? NSNumber)?.uint64Value
                    }
                }
                let samePairs = pairs == model.pairs
                #expect(samePairs, "\(wingID) pairs: \(pairs.count) terms against \(model.pairs.count)")
                #expect(counts.first?.docCount == Int64(model.count), "\(wingID) doc count")
                #expect(counts.first?.vocabSize == Int64(model.pairs.count))
                let modelKeys = model.refs.keys.sorted().map { "\($0)/\(model.refs[$0]!.revision)/\(model.refs[$0]!.digest)" }
                #expect(references.map(\.key) == modelKeys)
            }
        }
    }
}
