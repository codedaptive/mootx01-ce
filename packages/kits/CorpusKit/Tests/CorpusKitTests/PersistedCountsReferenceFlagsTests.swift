import Foundation
import PersistenceKit
import Testing
@testable import CorpusKit

private let term = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef"

private func reference(flags: Int64, terms: [String] = []) -> PersistedCountsReference {
    PersistedCountsReference(
        modelID: "model", modelVersion: "v1", contentID: "content",
        revision: 7, digest: "digest", updatedAt: Date(timeIntervalSince1970: 0),
        flags: flags, growthTermDigests: terms)
}

private func row(ext: TypedValue?) -> StorageRow {
    var values: [String: TypedValue] = [
        "model_id": .text("model"),
        "model_version": .text("v1"),
        "content_id": .text("content"),
        "revision": .int(7),
        "digest": .text("digest"),
        "updated_at": .timestamp(Date(timeIntervalSince1970: 0)),
    ]
    values["ext"] = ext
    return StorageRow(values: values)
}

@Suite struct PersistedCountsReferenceFlagsTests {
    @Test func defaultFlagsAreZeroAndNotSubsumed() {
        let value = PersistedCountsReference(
            modelID: "model", modelVersion: "v1", contentID: "content",
            revision: 7, digest: "digest", updatedAt: Date(timeIntervalSince1970: 0))
        #expect(value.flags == 0)
        #expect(!value.isSubsumed)
    }

    @Test func subsumedBitIsBitZero() {
        #expect(PersistedCountsReference.flagSubsumed == 1)
    }

    @Test func subsumedFlagReadsTrue() {
        let value = reference(flags: PersistedCountsReference.flagSubsumed)
        #expect(value.isSubsumed)
        #expect(value.flags & 1 != 0)
    }

    @Test func otherBitsDoNotReadAsSubsumed() {
        #expect(!reference(flags: 2).isSubsumed)
        #expect(reference(flags: 3).isSubsumed)
    }

    @Test func noSignBitInDefault() {
        let value = PersistedCountsReference(
            modelID: "model", modelVersion: "v1", contentID: "content",
            revision: 7, digest: "digest", updatedAt: Date(timeIntervalSince1970: 0))
        #expect(value.flags & Int64.min == 0)
    }

    @Test func decodesTodaysSubsumedRow() throws {
        let data = Data(#"{"kind":"subsumed"}"#.utf8)
        for ext in [TypedValue.json(data), .blob(data)] {
            let value = try #require(CorpusProviderCountsStore.decodeReference(row(ext: ext)))
            #expect(value.isSubsumed)
            #expect(value.flags == 1)
            #expect(value.growthTermDigests.isEmpty)
        }
    }

    @Test func decodesTodaysGrowthRow() throws {
        let data = Data(
            #"{"kind":"growth","terms":["0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef"]}"#.utf8)
        for ext in [TypedValue.json(data), .blob(data)] {
            let value = try #require(CorpusProviderCountsStore.decodeReference(row(ext: ext)))
            #expect(value.flags == 0)
            #expect(value.growthTermDigests == ["0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef"])
        }
    }

    @Test func decodesTodaysNullExtRow() throws {
        let nullValue = try #require(CorpusProviderCountsStore.decodeReference(row(ext: .null)))
        let absentValue = try #require(CorpusProviderCountsStore.decodeReference(row(ext: nil)))
        #expect(nullValue.flags == 0)
        #expect(absentValue.flags == 0)
    }

    @Test func roundTripPreservesSubsumedBit() throws {
        let subsumed = reference(flags: PersistedCountsReference.flagSubsumed)
        let subsumedExt = try #require(CorpusProviderCountsStore.referenceExt(for: subsumed))
        let decodedSubsumed = try #require(CorpusProviderCountsStore.decodeReference(row(ext: .json(subsumedExt))))
        #expect(decodedSubsumed.isSubsumed)
        #expect(decodedSubsumed.flags == 1)

        let growth = reference(flags: 0, terms: [term])
        let growthExt = try #require(CorpusProviderCountsStore.referenceExt(for: growth))
        let decodedGrowth = try #require(CorpusProviderCountsStore.decodeReference(row(ext: .json(growthExt))))
        #expect(decodedGrowth.flags == 0)
        #expect(decodedGrowth.growthTermDigests == ["0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef"])
    }
}
