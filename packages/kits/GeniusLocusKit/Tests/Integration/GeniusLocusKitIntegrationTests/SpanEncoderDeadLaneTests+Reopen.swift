import Foundation
import Testing
import CorpusKit
import SynapseKit
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import GeniusLocusKitTestSupport
@testable import GeniusLocusKit

// SpanEncoderDeadLaneTests: reopening an estate clears the dead cause and fences the old encoder watch.

extension SpanEncoderDeadLaneTests {
    @Test func reopeningClearsDeadCauseAndFencesOldWatch() async throws {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "dead-reopen")
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: factOffNow)
        let handle = try await kit.open(storage: storage, owner: owner, now: factOffNow)
        let builds = DeadLaneBuilds()
        let (entries, entry) = AsyncStream<Void>.makeStream()
        let (release, gate) = AsyncStream<Void>.makeStream()
        defer { entry.finish(); gate.finish() }
        let oldBase = DelayedDeadLaneEncoder(entries: entry, release: release)
        await kit.installSpanEncoderMaker { _, _, _, _ in
            await builds.mark()
            return oldBase
        }
        await kit.setModelDirectoryResolver(DeadLaneDirectory())
        await kit.activateSpanEncoder(for: handle, seedIfAbsent: true)
        let oldWatch = try #require(await kit.registeredSpanEncoder(for: handle))
        let late = Task { try await oldWatch.encodeQuery("late") }
        var iterator = entries.makeAsyncIterator()
        _ = await iterator.next()
        await #expect(throws: EncoderError.modelDead("old open")) { try await oldWatch.encodeQuery("first") }
        #expect(await kit.spanEncoderLaneDeadCause(for: handle) != nil)
        try await kit.close(handle)
        let reopened = try await kit.open(storage: storage, owner: owner, now: factOffNow)
        #expect(reopened == handle)
        #expect(await kit.spanEncoderLaneDeadCause(for: reopened) == nil)
        await kit.installSpanEncoderMaker { spec, _, _, _ in await builds.make(spec) }
        await kit.activateSpanEncoder(for: reopened, seedIfAbsent: false)
        #expect(await builds.count == 2)
        let live = try #require(await kit.registeredSpanEncoder(for: reopened))
        #expect(!(live is DeadSpanEncoderLane))
        #expect(await kit.spanEncoder(for: reopened, lane: .recall, now: fixedReferenceTime) != nil)
        gate.finish()
        await #expect(throws: EncoderError.modelDead("old open")) { try await late.value }
        #expect(await kit.spanEncoderLaneDeadCause(for: reopened) == nil)
        #expect(await kit.spanEncoder(for: reopened, lane: .recall, now: fixedReferenceTime) != nil)
        try await kit.close(reopened)
    }
}
