import Foundation
import GeniusLocusKitTestSupport
import LocusKit
import Testing
@testable import GeniusLocusKit

@Suite("Retrain census race", .scratchDirectory)
struct RetrainCensusRaceTests {
    @Test(arguments: [
        ("a fold during the retrain keeps the recount", true, 1),
        ("no fold during the retrain settles at 0", false, 0),
    ])
    func retrainCensusRace(_ name: String, foldDuringRetrain: Bool, expectedDebt: Int) async throws {
        let now = Date()
        let (kit, handle) = try await openRetrainEstate(TestScratch.directory, owed: true, now: now)
        let unregistered = GeniusLocusKit()
        #expect(await unregistered.recallGeneration(of: handle) == 0)
        do {
            try await unregistered.reindexCorpus(handle: handle, now: now)
            Issue.record("An unregistered handle must throw estateNotOpen")
        } catch GeniusLocusKitError.estateNotOpen(let estateUUID) {
            #expect(estateUUID == handle.estateUUID)
        }
        #expect(await unregistered.recallGeneration(of: handle) == 2)

        try #require(try await kit.basisRetrainOwed(for: handle))
        // The first census sets its cursor just before its `now`. The setup's
        // writes carry the real clock, so the census reads it after the setup
        // and those writes are never folded later.
        let census = Date().addingTimeInterval(0.5)
        let later = census.addingTimeInterval(1)
        try #require(try await kit.dutyDebt(.retrainBasis, in: handle, now: census) == 1)
        let beforeBegan = await kit.recallGeneration(of: handle)
        await kit.basisRetrainBegan(handle)
        #expect(await kit.recallGeneration(of: handle) == beforeBegan + 1)

        if foldDuringRetrain {
            let frame = CaptureFrame(content: "a drawer written during retraining", channel: .typed,
                room: "growth", latticeAnchor: .udc("000"), addedBy: "drain",
                embeddingModelID: "deterministic", sensitivity: .normal, wing: "bench")
            _ = try await kit.captureBatch(handle, [frame], now: later)
            #expect(try await kit.dutyDebt(.retrainBasis, in: handle, now: later) == 1)
        }

        await kit.recordRetrainOutcome(handle, completed: true)
        let beforeEnded = await kit.recallGeneration(of: handle)
        await kit.basisRetrainEnded(handle)
        #expect(await kit.recallGeneration(of: handle) == beforeEnded + 1)
        #expect(try await kit.dutyDebt(.retrainBasis, in: handle, now: later) == expectedDebt)
        try await kit.close(handle)
    }
}
