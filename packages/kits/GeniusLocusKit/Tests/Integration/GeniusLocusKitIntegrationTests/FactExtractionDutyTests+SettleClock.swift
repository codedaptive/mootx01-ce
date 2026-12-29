import FactExtractionKit
import FactExtractionKitProviders
import Foundation
import Testing
@_spi(Testing) @testable import GeniusLocusKit

extension FactExtractionDutyTests {
    @Test("settling rereads the caller clock after a batch before judging retries")
    func settleUsesClockAfterBatch() async throws {
        let (kit, handle) = try await openEstate(owner: "settle-clock")
        let retry = try await capture(kit, handle, content: Self.twoWindowText)
        _ = try await activateTwoWindowExtractor(kit, handle, recipe: "settle-clock")
        #expect(try await kit.runFactExtractionBatch(handle, now: now).chunksProcessed == 1)
        let retryAt = now.addingTimeInterval(180)
        try await seedCheckpoint(kit, handle, sourceID: retry.id) {
            $0.outcome = .retryScheduled
            $0.nextAttemptAt = retryAt.timeIntervalSince1970
        }
        let trigger = try await capture(kit, handle, content: "This source advances the clock.")
        let calls = RelibraryCalls()
        let start = now
        let model = FactExtractorModelSpec(providerID: "test-provider", modelID: "nuextract-test",
            modelVersion: "q8", schemaVersion: "kgfact-extraction-v1",
            extractorKind: .specializedModel, maximumInputCharacters: 700, maximumFactsPerSource: 8)
        let extractor = ClosureFactExtractor(spec: model) { request in
            if request.sourceID == trigger.id {
                calls.add()
                throw FactExtractionError.unavailable("fixture provider unavailable")
            }
            return FactExtractionResponse(sourceDigest: request.sourceDigest,
                providerID: model.providerID, modelID: model.modelID,
                modelVersion: model.modelVersion, schemaVersion: model.schemaVersion, candidates: [])
        }
        _ = try await kit.activateFactExtractor(extractor, recipeID: "settle-clock", for: handle)
        #expect(try await kit.factExtractionWorkStatus(handle, now: start).retrying == 1)

        _ = try await kit.payDutyUntilSettled(.factExtraction, in: handle, now: start,
            clock: { start.addingTimeInterval(calls.value == 0 ? 0 : 181) })

        #expect(calls.value > 0)
        #expect(try await !kit.estate(for: handle).kgFacts(sourceDrawerIDEq: retry.id).isEmpty)
    }

    @Test("settling retries work that became due during a no-progress pass")
    func settleWaitsFromClockWhenNoProgress() async throws {
        let (kit, handle) = try await openEstate(owner: "settle-clock-no-progress")
        let retry = try await capture(kit, handle, content: Self.twoWindowText)
        _ = try await activateTwoWindowExtractor(kit, handle, recipe: "settle-clock-no-progress")
        #expect(try await kit.runFactExtractionBatch(handle, now: now).chunksProcessed == 1)
        let start = now
        try await seedCheckpoint(kit, handle, sourceID: retry.id) {
            $0.outcome = .retryScheduled
            $0.nextAttemptAt = start.addingTimeInterval(180).timeIntervalSince1970
        }
        #expect(try await kit.factExtractionWorkStatus(handle, now: start).retrying == 1)

        _ = try await kit.payDutyUntilSettled(.factExtraction, in: handle, now: start,
            clock: { start.addingTimeInterval(181) })

        #expect(try await !kit.estate(for: handle).kgFacts(sourceDrawerIDEq: retry.id).isEmpty)
    }
}
