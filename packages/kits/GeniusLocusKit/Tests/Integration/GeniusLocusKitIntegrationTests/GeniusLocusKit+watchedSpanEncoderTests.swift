import Foundation
import Testing
import CorpusKit
import GeniusLocusKitTestSupport
@testable import GeniusLocusKit

@Suite struct WatchedSpanEncoderTests {
    @Test func watchedFatalQueryTurnsLaneOff() async throws {
        let kit = GeniusLocusKit()
        let handle = try await kit.openFakeEstate(spec: .floor)
        let generation = await kit.derivedRebuildGenerations[handle]
        let watch = await kit.watchedSpanEncoder(ScriptedSpanEncoder(failure: .modelDead("x")), for: handle, openGeneration: generation)
        await #expect(throws: EncoderError.modelDead("x")) { try await watch.encodeQuery("query") }
        #expect(await kit.spanEncoderLaneDeadCause(for: handle) == "encode model dead (x)")
    }

    @Test func watchedNonFatalQueryLeavesLaneLive() async throws {
        let kit = GeniusLocusKit()
        let handle = try await kit.openFakeEstate(spec: .floor)
        let generation = await kit.derivedRebuildGenerations[handle]
        let watch = await kit.watchedSpanEncoder(ScriptedSpanEncoder(failure: .loadFailed("x")), for: handle, openGeneration: generation)
        await #expect(throws: EncoderError.loadFailed("x")) { try await watch.encodeQuery("query") }
        #expect(await kit.spanEncoderLaneDeadCause(for: handle) == nil)
    }

    @Test func watchedOldQueryCannotTurnLaterOpenOff() async throws {
        let kit = GeniusLocusKit()
        let handle = try await kit.openFakeEstate(spec: .floor)
        let generation = await kit.derivedRebuildGenerations[handle]
        let watch = await kit.watchedSpanEncoder(ScriptedSpanEncoder(failure: .modelDead("x")), for: handle, openGeneration: generation)
        await kit.fakeLaterOpen(handle)
        await #expect(throws: EncoderError.modelDead("x")) { try await watch.encodeQuery("query") }
        #expect(await kit.spanEncoderLaneDeadCause(for: handle) == nil)
    }

    @Test func anExistingWatchIsNotWrappedAgain() async throws {
        let kit = GeniusLocusKit()
        let handle = try await kit.openFakeEstate(spec: .floor)
        let generation = await kit.derivedRebuildGenerations[handle]
        let base = ScriptedSpanEncoder()
        let first = await kit.watchedSpanEncoder(base, for: handle, openGeneration: generation)
        let second = await kit.watchedSpanEncoder(first, for: handle, openGeneration: generation)
        let watch = try #require(second as? SpanEncoderLaneWatch)
        #expect((watch.base as? ScriptedSpanEncoder) === base)
    }

    @Test func aWatchFromAnEarlierOpenIsWatchedAgain() async throws {
        let kit = GeniusLocusKit()
        let handle = try await kit.openFakeEstate(spec: .floor)
        let generation = await kit.derivedRebuildGenerations[handle]
        let base = ScriptedSpanEncoder()
        let first = await kit.watchedSpanEncoder(base, for: handle, openGeneration: generation)
        let second = await kit.watchedSpanEncoder(
            first, for: handle, openGeneration: (generation ?? 0) &+ 1)
        let watch = try #require(second as? SpanEncoderLaneWatch)
        let earlier = try #require(watch.base as? SpanEncoderLaneWatch)
        #expect((earlier.base as? ScriptedSpanEncoder) === base)
    }
}
