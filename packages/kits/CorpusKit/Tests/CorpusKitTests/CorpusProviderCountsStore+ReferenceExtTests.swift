import Foundation
import Testing
@testable import CorpusKit

private func reference(flags: Int64, terms: [String] = []) -> PersistedCountsReference {
    PersistedCountsReference(
        modelID: "model", modelVersion: "v1", contentID: "content",
        revision: 7, digest: "digest", updatedAt: Date(timeIntervalSince1970: 0),
        flags: flags, growthTermDigests: terms)
}

@Suite struct CorpusProviderCountsStoreReferenceExtTests {
    @Test func encodeSubsumedWritesTodaysMarker() {
        let value = reference(flags: PersistedCountsReference.flagSubsumed, terms: [
            "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef"
        ])
        #expect(CorpusProviderCountsStore.referenceExt(for: value) == Data(#"{"kind":"subsumed"}"#.utf8))
    }

    @Test func encodeGrowthWritesTodaysBytes() {
        let value = reference(flags: 0, terms: [
            "ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff",
            "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef",
            "ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff",
            "invalid"
        ])
        #expect(CorpusProviderCountsStore.referenceExt(for: value) == Data(#"{"kind":"growth","terms":["0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef","ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff"]}"#.utf8))
    }

    @Test func encodeWithoutValidTermsWritesNothing() {
        #expect(CorpusProviderCountsStore.referenceExt(for: reference(flags: 0)) == nil)
        #expect(CorpusProviderCountsStore.referenceExt(for: reference(flags: 0, terms: ["invalid"])) == nil)
    }
}
