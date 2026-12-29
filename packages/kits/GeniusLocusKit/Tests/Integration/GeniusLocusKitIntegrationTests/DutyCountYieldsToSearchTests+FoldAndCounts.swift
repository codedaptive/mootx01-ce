import Foundation
import GeniusLocusKitTestSupport
import LocusKit
import os
import Testing
@testable import GeniusLocusKit

extension DutyCountYieldsToSearchTests {
    @Test("an interrupted audit page keeps its cursor and retained owed set")
    func anomalySweepFoldGivesWay() async throws {
        let now = Date(timeIntervalSince1970: 1_800_000_000)
        let (kit, handle) = try await openBareEstate()
        #expect(try await kit.anomalySweepOwedContainers(handle, now: now)?.isEmpty == true)
        let checkpoints = try await kit.factCheckpoints(handle)
        let cursor = try await checkpoints.read(id: GeniusLocusKit.anomalySweepCursorID, stream: GeniusLocusKit.anomalySweepStream)
        let before = await kit.anomalySweepOwedByHandle[handle]?.containers ?? []
        for room in ["alpha", "beta", "gamma"] {
            _ = try await kit.capture(handle, CaptureFrame(content: "garden \(room)", channel: .typed,
                room: room, latticeAnchor: .udc("000"), addedBy: "fold-test", embeddingModelID: "test-model-v1"),
                now: now.addingTimeInterval(1))
        }
        let gate = kit.foregroundGate
        let calls = OSAllocatedUnfairLock<Int>(initialState: 0)
        let result = try await ForegroundGate.$dutyCountProbe.withValue({
            let count = calls.withLock { value in value += 1; return value }
            if count == 2 { gate.enter() }
        }) {
            try await kit.anomalySweepOwedContainers(handle, now: now.addingTimeInterval(2))
        }
        #expect(result == nil)
        #expect(calls.withLock { $0 } == 2)
        #expect(try await checkpoints.read(id: GeniusLocusKit.anomalySweepCursorID, stream: GeniusLocusKit.anomalySweepStream) == cursor)
        #expect(await kit.anomalySweepOwedByHandle[handle]?.containers ?? [] == before)
        if calls.withLock({ $0 }) >= 2 { gate.leave() }
        let recovered = try #require(await kit.anomalySweepOwedContainers(handle, now: now.addingTimeInterval(3)))
        #expect(Set(recovered.map(\.room)) == ["alpha", "beta", "gamma"])
        try await kit.close(handle)
    }

    @Test("an anomaly batch whose owed listing gives way reports the give-way")
    func anomalySweepListingGiveWayReachesTheBatch() async throws {
        let now = Date(timeIntervalSince1970: 1_800_000_000)
        let (kit, handle) = try await openBareEstate()
        #expect(try await kit.anomalySweepOwedContainers(handle, now: now)?.isEmpty == true)
        _ = try await kit.capture(handle, CaptureFrame(content: "garden alpha", channel: .typed,
            room: "alpha", latticeAnchor: .udc("000"), addedBy: "fold-test", embeddingModelID: "test-model-v1"),
            now: now.addingTimeInterval(1))
        let gate = kit.foregroundGate
        let calls = OSAllocatedUnfairLock<Int>(initialState: 0)
        let result = try await ForegroundGate.$dutyCountProbe.withValue({
            let count = calls.withLock { value in value += 1; return value }
            if count == 1 { gate.enter() }
        }) {
            try await kit.runDutyBatch(.anomalySweep, in: handle, now: now.addingTimeInterval(2))
        }
        #expect(result.units == 0)
        #expect(result.gaveWay)
        #expect(calls.withLock { $0 } == 1)
        if calls.withLock({ $0 }) > 0 { gate.leave() }
        try await kit.close(handle)
    }
}
