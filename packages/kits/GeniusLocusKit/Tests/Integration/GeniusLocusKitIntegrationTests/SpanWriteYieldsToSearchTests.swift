import Foundation
import GeniusLocusKitTestSupport
import LocusKit
import os
import Testing
@testable import GeniusLocusKit

@Suite(.scratchDirectory)
struct SpanWriteYieldsToSearchTests {
    @Test func spanWriteYieldsToSearch() async throws {
        let now = Date(timeIntervalSince1970: 1_800_000_000)
        let url = scratchURL(prefix: "span-write-search")
        let kit = GeniusLocusKit()
        await kit.setModelDirectoryResolver(SpyResolver())
        let handle = try await kit.provision(
            newDatabase: try newEstateDatabase(at: url), storage: try sqliteStorageAt(url),
            owner: OwnerCredentials(ownerIdentifier: "span-write-search"),
            params: glkParams(estateName: "SpanWriteSearch"), now: now)
        let estate = try await kit.estate(for: handle)
        let store = try #require(await kit.registeredVectorStore(for: handle))
        var needleID = ""
        for index in 0..<20 {
            let drawer = try await kit.capture(handle, CaptureFrame(
                content: index == 0 ? "quartzneedle garden" : "ordinary garden \(index)",
                channel: .typed, room: "room", latticeAnchor: .udc("000"),
                addedBy: "span-write-search", embeddingModelID: "test-model-v1", wing: "one"), now: now)
            if index == 0 { needleID = drawer.id }
        }
        let owed = try await estate.countSpanIndexDebt()
        #expect(owed >= 20)
        let encoder = ScriptedSpanEncoder()
        let gate = kit.foregroundGate
        let calls = OSAllocatedUnfairLock<Int>(initialState: 0)
        defer { if gate.isBusy { gate.leave() } }
        let first = try await ForegroundGate.$spanWriteChunkProbe.withValue({
            let count = calls.withLock { value in value += 1; return value }
            if count == 2 { gate.enter() }
        }) {
            try await kit.spanEncodeBatchOutcome(handle: handle, encoder: encoder, store: store, limit: 64, now: now)
        }
        #expect(calls.withLock { $0 } == 2)
        #expect(first.units == 8)
        #expect(first.gaveWay)
        #expect(gate.isBusy)
        #expect(try await estate.countSpanIndexDebt() == owed - 8)
        let found = try await kit.recall(handle, RecallFrame(
            filterChain: [.unconfirmed, .contentMatches("quartzneedle")],
            hydrationLevel: .structured, ordering: .byEventTimeDesc), now: now)
        #expect(found.map(\.id) == [needleID])
        #expect(gate.isBusy)
        gate.leave()
        let second = try await kit.runSpanEncodeBatch(handle: handle, encoder: encoder, store: store, limit: 64, now: now)
        #expect(second == owed - 8)
        #expect(try await estate.countSpanIndexDebt() == 0)
        try await kit.close(handle)
    }
}
