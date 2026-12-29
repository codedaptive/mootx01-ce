// BasisOwedStatusTests.swift
//
// The drain-status "is a basis retrain owed" check runs on every status poll.
// It must read only the persisted basis's trained count (never the basis
// payload) and count indexed rows with one aggregate (never read the state
// rows), and it must answer exactly what the full-load computation answers.
//
// Tested here:
//   1. The owed answer equals the reference (full `BasisStore.load` + every
//      index-state row) in each state: never trained, basis row missing,
//      trained and not grown, trained and grown past the gate.
//   2. Read counters on the storage: polling the check reads zero basis
//      payload rows and zero index-state rows (and a control `load` does read
//      payload rows, so the counter is live).

import Testing
import Foundation
import PersistenceKit
import CorpusKitProviders
@testable import CorpusKit
import CorpusKitTestSupport

@Suite("basis owed status reads", .serialized, .scratchDirectory)
struct BasisOwedStatusTests {
    @Test("owed answer matches the full-load path in every state")
    func matchesFullLoadPath() async throws {
        let (storage, _) = try await makeCounted()
        let source = MapSource()
        await seed(source, 50)
        let engine = try await makeEngine(storage, source)
        defer { Task { await storage.close() } }
        let now = Date(timeIntervalSince1970: 1_700_000_000)

        // Never trained: the slot digest is the untrained sentinel; owed.
        #expect(try await engine.basisRetrainOwed(), "never trained: owed")

        // Trained and not grown.
        try await engine.reindex(now: now)
        #expect(try await referenceOwed(storage) == false)
        #expect(try await engine.basisRetrainOwed() == (try await referenceOwed(storage)))
        #expect(try await engine.basisRetrainOwed() == false, "trained, not grown")

        // At the stable-basis threshold of 50, indexContent no longer retrains on
        // every addition, so 25 writes reach max(growthFloor, ceil(5)) = 25 growth.
        for i in 50..<75 {
            let id = String(format: "owed-%03d", i)
            await source.put(id: id, text: "owed corpus row \(i) gamma delta")
            _ = try await engine.indexContent(id: id, now: now.addingTimeInterval(Double(i)))
        }
        #expect(try await referenceOwed(storage))
        #expect(try await engine.basisRetrainOwed() == (try await referenceOwed(storage)))
        #expect(try await engine.basisRetrainOwed(), "grown past the gate")

        // Retrain, then remove the basis rows while the slot digest stays set:
        // "no persisted basis row" is owed, as the full-load path says. The
        // forced train is the retrain a reindex runs; the re-embed that follows
        // it in a reindex changes neither the basis and counts rows nor the
        // indexed count the owed check reads.
        try await engine.trainTrainableSlots(now: now.addingTimeInterval(1_000), force: true)
        #expect(try await engine.basisRetrainOwed() == false)
        try await BasisStore(storage: storage).deleteAll()
        #expect(try await referenceOwed(storage))
        #expect(try await engine.basisRetrainOwed() == (try await referenceOwed(storage)))
        #expect(try await engine.basisRetrainOwed(), "no basis row: owed")
    }

    @Test("polling the owed check reads no basis payload and no state rows")
    func readsNoPayloadAndNoStateRows() async throws {
        let (storage, counters) = try await makeCounted()
        let source = MapSource()
        await seed(source, 4)
        let engine = try await makeEngine(storage, source)
        defer { Task { await storage.close() } }
        let now = Date(timeIntervalSince1970: 1_700_000_000)
        // The poll needs checkpoints and trained metadata, not vectors. Structural
        // indexing skips RI projection; training publishes the basis and counts
        // without the shadow-generation re-embed a full reindex performs.
        for id in try await source.activeContentIDs() {
            try await engine.indexContentStructural(id: id, now: now)
        }
        try await engine.trainTrainableSlots(now: now, force: true)

        // Control: the full load and the state read do count, so the counters are live.
        counters.reset()
        _ = try await BasisStore(storage: storage).load(
            modelID: Self.riModelID, modelVersion: RandomIndexingProvider().modelVersion)
        #expect(counters.basisPayloadRows >= 1, "control read")
        _ = try await CorpusIndexStateStore(storage: storage).allStates()
        #expect(counters.indexStateRows >= 4, "control state read")

        counters.reset()
        for _ in 0..<5 { #expect(try await engine.basisRetrainOwed() == false) }
        #expect(counters.basisPayloadRows == 0, "no basis payload read")
        #expect(counters.indexStateRows == 0, "no state row read")
    }

}
