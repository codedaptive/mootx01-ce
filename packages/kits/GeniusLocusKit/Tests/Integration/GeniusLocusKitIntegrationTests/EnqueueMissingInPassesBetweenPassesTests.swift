import Foundation
import GeniusLocusKitTestSupport
import LocusKit
import PersistenceKit
import PersistenceKitSQLite
import Testing
@testable import GeniusLocusKit

@Suite(.timeLimit(.minutes(1)), .scratchDirectory)
struct EnqueueMissingInPassesBetweenPassesTests {
    @Test
    func anotherSweepBetweenPassesDoesNotEnqueueDrawersTwice() async throws {
        let fixture = EncodeDrainNearRealtimeTests()
        let (kit, handle) = try await fixture.provisionGLKEstate()
        defer { Task { try? await kit.close(handle) } }
        await kit.setReindexMaxJobsForTests(1)
        let now = EncodeDrainNearRealtimeTests.writeInstant
        try await fixture.awaitBackgroundEncodeSettled(kit, handle)
        let drawers = try await kit.captureBatch(handle, (0..<3).map {
            fixture.captureFrame("between passes \($0)")
        }, now: now)
        let ids = Set(drawers.map(\.id))
        let corpus = try #require(await kit.corpusKits[handle])
        kit.foregroundGate.enter()
        defer { kit.foregroundGate.leave() }
        var passes = 0
        let result = try await kit.enqueueMissingInPasses(handle: handle, among: ids, now: now) { _ in
            passes += 1
            if passes == 1 {
                let added = try await kit.enqueueMissingDrawers(handle: handle, among: ids, now: now)
                #expect(added == MissingDrawersReport(enqueued: 2, missing: 2))
            }
        }
        #expect(result?.enqueued == 1)
        #expect(passes == 3)
        #expect(try await corpus.liveEncodeContentIDs() == ids)
    }

    @Test
    func drawersIndexedBetweenPassesAreNotEnqueuedAgain() async throws {
        let fixture = EncodeDrainNearRealtimeTests()
        let (kit, handle) = try await fixture.provisionGLKEstate()
        defer { Task { try? await kit.close(handle) } }
        await kit.setReindexMaxJobsForTests(1)
        let now = EncodeDrainNearRealtimeTests.writeInstant
        try await fixture.awaitBackgroundEncodeSettled(kit, handle)
        let drawers = try await kit.captureBatch(handle, (0..<3).map {
            fixture.captureFrame("indexed between passes \($0)")
        }, now: now)
        let ids = Set(drawers.map(\.id))
        let corpus = try #require(await kit.corpusKits[handle])
        kit.foregroundGate.enter()
        var gateHeld = true
        defer { if gateHeld { kit.foregroundGate.leave() } }
        var passes = 0
        let result = try await kit.enqueueMissingInPasses(handle: handle, among: ids, now: now) { _ in
            passes += 1
            if passes == 1 {
                #expect(try await kit.enqueueMissingDrawers(handle: handle, among: ids, now: now) == MissingDrawersReport(enqueued: 2, missing: 2))
                kit.foregroundGate.leave()
                gateHeld = false
                try await fixture.awaitBackgroundEncodeSettled(kit, handle)
                #expect(try await corpus.liveEncodeContentIDs().isEmpty)
                #expect(try await corpus.indexedSourceIDs(among: ids) == ids)
            }
        }
        #expect(result?.enqueued == 1)
        #expect(passes == 3)
        #expect(try await corpus.liveEncodeContentIDs().isEmpty)
    }

    @Test(arguments: [false, true])
    func closeOrReopenBetweenPassesThrowsEstateNotOpen(reopenBetweenPasses: Bool) async throws {
        let fixture = EncodeDrainNearRealtimeTests()
        let root = TestScratch.directory.appendingPathComponent("passes-\(UUID().uuidString)")
        let now = EncodeDrainNearRealtimeTests.writeInstant
        let (kit, handle) = try await openDrainEstate(root, drawers: 0, now: now)
        defer { Task { try? await kit.close(handle) } }
        await kit.setReindexMaxJobsForTests(1)
        try await fixture.awaitBackgroundEncodeSettled(kit, handle)
        let drawers = try await kit.captureBatch(handle, (0..<3).map {
            fixture.captureFrame("close between passes \($0)")
        }, now: now)
        let ids = Set(drawers.map(\.id))
        let original = try #require(await kit.corpusKits[handle])
        kit.foregroundGate.enter()
        defer { kit.foregroundGate.leave() }
        let config = EstateConfiguration(estateID: UUID(),
            backend: .sqlite(url: root.appendingPathComponent("estate.sqlite")), encryptionConfig: .plaintext)
        let owner = OwnerCredentials(ownerIdentifier: "drain-checkpoint")
        var firstPassIDs = Set<String>()
        var passes = 0
        await #expect(throws: GeniusLocusKitError.estateNotOpen(estateUUID: handle.estateUUID)) {
            _ = try await kit.enqueueMissingInPasses(handle: handle, among: ids, now: now) { corpus in
                passes += 1
                firstPassIDs = try await corpus.liveEncodeContentIDs()
                #expect(firstPassIDs.count == 1)
                #expect(firstPassIDs.isSubset(of: ids))
                try await kit.close(handle)
                if reopenBetweenPasses {
                    let storage = try SQLiteStorage(configuration: config)
                    let reopened = try await kit.open(storage: storage, owner: owner, now: now)
                    #expect(reopened == handle)
                    try await kit.wireGLKSubstores(for: reopened, backingStorage: storage,
                                                   embeddingModels: [.deterministic], now: now)
                    _ = try await kit.estate(for: handle)
                    let replacement = try #require(await kit.corpusKits[handle])
                    #expect(replacement !== original)
                }
            }
        }
        #expect(passes == 1)
        if !reopenBetweenPasses {
            let storage = try SQLiteStorage(configuration: config)
            let reopened = try await kit.open(storage: storage, owner: owner, now: now)
            try await kit.wireGLKSubstores(for: reopened, backingStorage: storage,
                                           embeddingModels: [.deterministic], now: now)
        }
        let reopenedCorpus = try #require(await kit.corpusKits[handle])
        #expect(try await reopenedCorpus.liveEncodeContentIDs() == firstPassIDs)
    }
}
