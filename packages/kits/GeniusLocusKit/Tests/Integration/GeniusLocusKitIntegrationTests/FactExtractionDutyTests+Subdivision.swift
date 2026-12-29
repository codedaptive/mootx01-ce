import FactExtractionKit
import FactExtractionKitProviders
import Foundation
import GeniusLocusKitSchemaMigrations
import GeniusLocusKitTestSupport
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import QueueKit
import SubstrateTypes
import Testing
@_spi(Testing) @testable import GeniusLocusKit

extension FactExtractionDutyTests {
    @Test("a finder double throwing needsSubdivision halves maximumCharacters to the 128 floor, then rejects the source")
    func finderDoubleNeedsSubdivisionHalvesToFloorThenRejects() async throws {
        let (kit, handle) = try await openEstate(owner: "fact-finder-subdivision")
        let extractor = ClosureFactExtractor(spec: spec()) { _ in
            throw FactExtractionError.needsSubdivision("finder needs subdivision")
        }
        _ = try await kit.activateFactExtractor(extractor, recipeID: "finder-subdivision", for: handle)
        let source = try await capture(kit, handle, content: "Jack's birthday is June 20th.")

        for expected in [8192, 4096, 2048, 1024, 512, 256, 128] {
            let report = try await kit.runFactExtractionBatch(handle, limit: 1, now: now)
            #expect(report.failedSources == 1)
            #expect(report.rejectedSources == 0)
            let state = try #require(try await checkpoint(kit, handle, sourceID: source.id))
            #expect(state.maximumCharacters == expected)
            #expect(state.outcome == .needsSubdivision)
            #expect(state.nextAttemptAt == 0)
        }

        let report = try await kit.runFactExtractionBatch(handle, limit: 1, now: now)
        #expect(report.rejectedSources == 1)
        let state = try #require(try await checkpoint(kit, handle, sourceID: source.id))
        #expect(state.outcome == .rejected)
        #expect(state.maximumCharacters == 128)
    }
}
