// FactExtractionDutyTests+Leases.swift
// FactExtractionDutyTests: restarts and races that keep another worker's lease (suite declared in FactExtractionDutyTests.swift).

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
    @Test("a template-library swap does not take over a source another worker holds")
    func templateLibrarySwapKeepsAnotherWorkersLease() async throws {
        let (kit, handle) = try await openEstate(owner: "template-relibrary-lease")
        let drawer = try await capture(kit, handle,
            content: "Jane is an engineer at Acme." + String(repeating: " Trailing filler content.", count: 40))
        let firstCalls = RelibraryCalls(), secondCalls = RelibraryCalls()
        _ = try await kit.activateFactExtractor(try relibraryExtractor("lib-a", firstCalls), recipeID: "relibrary", for: handle)
        #expect(try await kit.runFactExtractionBatch(handle, now: now).chunksProcessed == 1)
        let held = now.addingTimeInterval(10_000).timeIntervalSince1970
        try await seedCheckpoint(kit, handle, sourceID: drawer.id) { $0.leaseUntil = held; $0.leaseToken = "other-worker" }
        _ = try await kit.activateFactExtractor(try relibraryExtractor("lib-b", secondCalls), recipeID: "relibrary", for: handle)
        let second = try await kit.runFactExtractionBatch(handle, now: now.addingTimeInterval(1))
        #expect(second.chunksProcessed == 0 && second.factsFiled == 0)
        #expect(secondCalls.value == 0, "the restart under lib-b waits for the holder's lease")
        #expect(try await checkpoint(kit, handle, sourceID: drawer.id)?.leaseToken == "other-worker")
    }

    @Test("every restart keeps the lease; a same-work restart also keeps the bound, backoff, first-owed time and refusal count")
    func restartScopesKeepWhatTheyShould() async throws {
        let (kit, handle) = try await openEstate(owner: "restart-scopes")
        let drawer = try await capture(kit, handle, content: "Jack's birthday is June 20th.")
        var held = FactExtractionProgress(sourceID: drawer.id, sourceDigest: "old", recipeID: "old", contentKind: 0, maximumCharacters: 1)
        held.leaseUntil = 99; held.leaseToken = "other-worker"; held.partialPasses = 1; held.nextAttemptAt = 50
        held.coordinationFirstOwedAt = 7; held.sourceChangeRefusals = 2; held.nextStart = 5
        var same = held
        same.restart(.sameWork, drawer: drawer, digest: "new", recipeID: "new", maximumCharacters: 9, typed: true)
        #expect(same.leaseUntil == 99 && same.leaseToken == "other-worker")
        #expect(same.partialPasses == 1 && same.nextAttemptAt == 50 && same.coordinationFirstOwedAt == 7 && same.sourceChangeRefusals == 2)
        #expect(same.nextStart == 0 && same.typed != nil && same.sourceDigest == "new" && same.recipeID == "new")
        var new = held
        new.restart(.newWork, drawer: drawer, digest: "new", recipeID: "new", maximumCharacters: 9, typed: false)
        #expect(new.leaseUntil == 99 && new.leaseToken == "other-worker", "every restart keeps the lease")
        #expect(new.partialPasses == nil && new.nextAttemptAt == 0 && new.coordinationFirstOwedAt == nil && new.sourceChangeRefusals == nil)
        #expect(new.nextStart == 0 && new.typed == nil)
    }

    @Test("a refusal reset that loses its checkpoint race leaves the other writer's state and counts the source skipped")
    func refusalResetLosingTheRaceCountsSkipped() async throws {
        let (kit, handle) = try await openEstate(owner: "refusal-race")
        let text = "Jack's birthday is June 20th."
        let drawer = try await capture(kit, handle, content: text)
        let model = spec()
        let extractor = ClosureFactExtractor(spec: model) { request in
            try await kit.mutate(handle, MutateFrame(rowID: drawer.id, kind: .correctTrust(.derived)), now: now)
            return FactExtractionResponse(sourceDigest: request.sourceDigest,
                providerID: model.providerID, modelID: model.modelID,
                modelVersion: model.modelVersion, schemaVersion: model.schemaVersion,
                candidates: [FactCandidate(subject: "Jack", predicate: "birthday", object: "June 20th",
                    evidenceQuote: text, confidence: 0.97, searchAliases: [])])
        }
        _ = try await kit.activateFactExtractor(extractor, recipeID: "refusal-race", for: handle)
        var work = try #require(try await kit.prepareFactExtractionBatch(handle, limit: 16, now: now))
        let queue = try #require(await kit.dreamingQueues[handle])
        // Another writer moves the checkpoint just before the refusal reset.
        work.beforeRefusalReset = { sourceID in
            let store = try QueueCheckpointStore(queue: queue)
            for payload in try await store.payloads(stream: GeniusLocusKit.factWorkStream) {
                var state = try JSONDecoder().decode(FactExtractionProgress.self, from: payload)
                guard state.sourceID == sourceID else { continue }
                state.reason = "moved by another writer"
                _ = try await store.compareAndSwap(id: GeniusLocusKit.factWorkID(sourceID), stream: GeniusLocusKit.factWorkStream,
                    expected: payload, payload: JSONEncoder().encode(state), stamp: HLC(physicalTime: 0, logicalCount: 0, nodeID: 0))
            }
        }
        let report = try await work.run()
        #expect(report.refusedSources == 0 && report.skippedSources == 1 && report.factsFiled == 0)
        #expect(try await checkpointReason(kit, handle, sourceID: drawer.id) == "moved by another writer",
            "the other writer's checkpoint stands")
    }

    /// Every restart cause the duty has, beyond the template-library swap and
    /// the access pin (tested above). A refusal resets inside the worker that
    /// holds the source, so it has no other worker's lease to keep.
    enum LeaseCause: String, CaseIterable, Sendable, CustomTestStringConvertible {
        case contentEdit, recipeChange, typedModeFlip, filteredNegative, qualificationChange
        var testDescription: String { rawValue }
    }

    // slow: five causes, each its own estate (a recipe change and a typed flip act on the whole estate)
    // with two fact batches (about 15 s for all five on a loaded host).
    @Test("a restart for any cause does not take over a source another worker holds", arguments: LeaseCause.allCases)
    func aRestartForAnyCauseKeepsAnotherWorkersLease(_ cause: LeaseCause) async throws {
        let (kit, handle) = try await openEstate(owner: "lease-\(cause.rawValue)")
        // The source is the two-window source (or the occupation source for a
        // qualification change), filed through LocusKit's capture directly rather than
        // the kit's verb. The verb adds the SSC-facts write and the wing-lexicon fold,
        // which the fact batch never reads (filing through LocusKit cut the five
        // causes from about 20 s to 15 s on a loaded host).
        let content = cause == .qualificationChange
            ? "Jane is an engineer at Acme." + String(repeating: " Trailing filler content.", count: 40)
            : Self.twoWindowText
        let drawer = try await kit.estate(for: handle).capture(CaptureFrame(
            content: content, channel: .typed, room: "facts",
            latticeAnchor: LatticeAnchor(udcCode: "000"), addedBy: "test",
            embeddingModelID: "test-v1", eventTime: now), now: now)
        if cause == .qualificationChange {
            _ = try await kit.activateFactExtractor(try relibraryExtractor("lib-a", RelibraryCalls()), recipeID: "lease-typed", for: handle)
        } else {
            _ = try await activateTwoWindowExtractor(kit, handle, recipe: "lease-\(cause.rawValue)")
        }
        #expect(try await kit.runFactExtractionBatch(handle, now: now).chunksProcessed == 1)
        let held = now.addingTimeInterval(10_000).timeIntervalSince1970
        try await seedCheckpoint(kit, handle, sourceID: drawer.id) { state in
            state.leaseUntil = held; state.leaseToken = "other-worker"
            if cause == .filteredNegative { state.outcome = .filteredNegative }
            if cause == .qualificationChange { state.typed?.qualifiedExcludedShapes = ["shape": ["excluded"]] }
        }
        let laterCalls = Tally()
        switch cause {
        case .contentEdit:
            let rows = try #require(await kit.storages[handle]).rowStore
            _ = try await rows.update(table: "drawers", values: ["content": .text(drawer.content + " Edited.")],
                where: .eq(Column(table: "drawers", name: "id"), .text(drawer.id)))
        case .recipeChange:
            let model = spec()
            _ = try await kit.activateFactExtractor(ClosureFactExtractor(spec: model) { request in
                await laterCalls.record()
                return FactExtractionResponse(sourceDigest: request.sourceDigest, providerID: model.providerID, modelID: model.modelID,
                    modelVersion: model.modelVersion, schemaVersion: model.schemaVersion, candidates: [])
            }, recipeID: "other-recipe", for: handle)
        case .typedModeFlip:
            _ = try await kit.activateFactExtractor(try relibraryExtractor("lib-a", RelibraryCalls()), recipeID: "lease-typed", for: handle)
        case .filteredNegative, .qualificationChange:
            break
        }
        let second = try await kit.runFactExtractionBatch(handle, now: now.addingTimeInterval(1))
        #expect(second.chunksProcessed == 0 && second.factsFiled == 0, "the restart waits for the holder's lease")
        #expect(await laterCalls.count == 0)
        #expect(try await checkpoint(kit, handle, sourceID: drawer.id)?.leaseToken == "other-worker")
    }
}
