// WingLexiconFoldBatchTests: batch tests. The suite and its traits are declared in WingLexiconFoldBatchTests.swift.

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
    @Test func oneBatchWritesTheSharedVectorBytes() async throws {
        let vector = try FoldVector.load()
        let now = Date(timeIntervalSince1970: vector.now)
        for wing in vector.wings {
            try await withMemoryStore { storage, store in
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

    @Test func oneBatchEqualsTheReferenceFold() async throws {
        let vector = try FoldVector.load()
        let now = Date(timeIntervalSince1970: vector.now)
        var wings = vector.wings.map { ($0.wingID, $0.batch) }
        wings.append(("5d4c3b2a-1f0e-4d9c-8b7a-6f5e4d3c2b1a", try await Self.bulk.value))
        for (wingID, batch) in wings {
            try await withMemoryStore { storage, store in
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

    /// State bits above the low six do not affect admission (the state is the
    /// low six bits), in both ports.
    @Test func highStateBitsAreMaskedForAdmission() async throws {
        try await withScratch { storage, store in
            let document = WingLexiconDocument(id: "high-bits", revision: 1, digest: "high-bits-digest",
                text: "anchor apple bright", rawState: 0x40 | 2, rawSensitivity: 0)
            try await storage.transaction(isolation: .serializable) { tx in
                try await store.foldMutations(wingID: "2f17c1ab-86b5-48a1-9d46-80e077660701", changes: [
                    WingLexiconChange(sourceID: document.id, previous: nil, current: document)],
                    now: Date(timeIntervalSince1970: 1), into: tx.rowStore)
            }
            #expect(try await snapshot(storage).1.map(\.contentID) == ["high-bits"])
        }
    }

    @Test func aThrowingTransactionLeavesNoLexiconChange() async throws {
        enum Injected: Error { case afterFold }
        let vector = try FoldVector.load()
        let wing = vector.wings[2]
        try await withScratch { storage, store in
            let batch = wing.batch
            await #expect(throws: Injected.self) {
                try await storage.transaction(isolation: .serializable) { tx in
                    try await store.foldMutations(wingID: wing.wingID, changes: batch, now: Date(timeIntervalSince1970: 1), into: tx.rowStore)
                    throw Injected.afterFold
                }
            }
            let (counts, references) = try await snapshot(storage)
            #expect(counts.isEmpty && references.isEmpty)
        }
    }

    @Test func nChangesToOneWingDecodeTheCountsRowOnce() async throws {
        try await withScratch { storage, store in
            let wingID = "2f17c1ab-86b5-48a1-9d46-80e077660701"
            @Sendable func document(_ i: Int) -> WingLexiconDocument {
                WingLexiconDocument(id: "row-\(i)", revision: 1, digest: "d\(i)", text: "anchor apple word\(i)",
                                    rawState: 0, rawSensitivity: 0)
            }
            try await storage.transaction(isolation: .serializable) { tx in
                try await store.foldMutations(wingID: wingID, changes: [
                    WingLexiconChange(sourceID: "row-0", previous: nil, current: document(0))],
                    now: Date(timeIntervalSince1970: 1), into: tx.rowStore)
            }
            let batch = (1...64).map { WingLexiconChange(sourceID: "row-\($0)", previous: nil, current: document($0)) }
            let probe = WingLexiconDecodeProbe()
            try await WingLexiconDecodeProbe.$current.withValue(probe) {
                try await storage.transaction(isolation: .serializable) { tx in
                    try await store.foldMutations(wingID: wingID, changes: batch,
                        now: Date(timeIntervalSince1970: 2), into: tx.rowStore)
                }
            }
            #expect(probe.decodes == 1)
            #expect(try await snapshot(storage).1.count == 65)
        }
    }
}
