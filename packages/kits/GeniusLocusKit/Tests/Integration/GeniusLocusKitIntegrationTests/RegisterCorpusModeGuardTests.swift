import Foundation
import Testing
import CorpusKit
import GeniusLocusKit
import GeniusLocusKitTestSupport

@Suite struct RegisterCorpusModeGuardTests {
    private static let now = Date(timeIntervalSince1970: 1_750_000_001)

    @Test func standaloneCorpusIsRefused() async throws {
        let (kit, handle) = try await openEstate(owner: "corpus-guard-empty")
        let corpus = try await standaloneCorpus()

        await #expect(throws: GeniusLocusKitError.corpusModeViolation(mode: .standalone, indexUnit: .wholeContent)) {
            try await kit.registerCorpus(corpus, for: handle)
        }
        await #expect(throws: GeniusLocusKitError.recallLaneUnavailable(.corpus)) {
            _ = try await kit.recall(handle, corpusOnlyRecallRequest(query: "guard"), now: Self.now)
        }
    }

    @Test func refusedCorpusLeavesRegisteredCorpus() async throws {
        let (kit, handle) = try await openEstate(owner: "corpus-guard-preserved")
        let attached = try await attachedCorpus(kit, handle, models: [.deterministic])
        try await kit.registerCorpus(attached, for: handle)
        let drawer = try await captureDrawer(kit, handle, tag: "preservationtoken")
        #expect(try await attached.indexContent(id: drawer.id, now: Self.now))
        let standalone = try await standaloneCorpus()

        await #expect(throws: GeniusLocusKitError.corpusModeViolation(mode: .standalone, indexUnit: .wholeContent)) {
            try await kit.registerCorpus(standalone, for: handle)
        }
        let result = try await kit.recall(handle, corpusOnlyRecallRequest(query: "preservationtoken"), now: Self.now)
        #expect(result.hits.contains { $0.drawer?.id == drawer.id && $0.sources.contains(.corpusBM25) })
    }

    @Test func attachedWholeContentCorpusRegisters() async throws {
        let (kit, handle) = try await openEstate(owner: "corpus-guard-attached")
        let corpus = try await attachedCorpus(kit, handle, models: [.deterministic])
        try await kit.registerCorpus(corpus, for: handle)
        let drawer = try await captureDrawer(kit, handle, tag: "registrationtoken")
        #expect(try await corpus.indexContent(id: drawer.id, now: Self.now))

        let result = try await kit.recall(handle, corpusOnlyRecallRequest(query: "registrationtoken"), now: Self.now)
        #expect(result.hits.contains { $0.drawer?.id == drawer.id && $0.sources.contains(.corpusBM25) })
    }
}
