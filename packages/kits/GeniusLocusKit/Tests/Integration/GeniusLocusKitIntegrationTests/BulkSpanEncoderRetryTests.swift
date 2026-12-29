import CorpusKit
import Foundation
import GeniusLocusKitTestSupport
import LocusKit
import Synchronization
import Testing
@testable import GeniusLocusKit

@Suite(.scratchDirectory)
struct BulkSpanEncoderRetryTests {
    private let kit = GeniusLocusKit()
    private let owner = OwnerCredentials(ownerIdentifier: "bulk-retry")
    private final class Attempts: Sendable {
        let count = Mutex(0)
    }
    private let attempts = Attempts()
    private let url = scratchURL(prefix: "glk-bulk-retry")

    private func provision(failures: Int = .max) async throws -> EstateHandle {
        await kit.setModelDirectoryResolver(SpyResolver())
        let handle = try await kit.provision(
            newDatabase: try newEstateDatabase(at: url), storage: try sqliteStorageAt(url), owner: owner,
            params: glkParams(estateName: "BulkRetryEstate"), now: fixedReferenceTime)
        await kit.setEncoderComputeUnits(EncoderComputeUnits(compute: .neuralEngine, bulk: .gpu))
        await kit.registerSpanEncoder(ScriptedSpanEncoder(), for: handle)
        await kit.installSpanEncoderMaker { [attempts] spec, _, _, _ in
            let attempt = attempts.count.withLock { $0 += 1; return $0 }
            if attempt <= failures { throw EncoderError.engineRefused("transient") }
            return ScriptedSpanEncoder(spec: spec)
        }
        await kit.setModelDirectoryResolver(FixedDirectoryResolver(directory: TestScratch.directory))
        return handle
    }

    @Test func failedBulkLoadIsNotRetriedBeforeItsTime() async throws {
        let handle = try await provision()
        for (seconds, expected) in [(0.0, 1), (29.0, 1), (30.0, 2)] {
            #expect(await kit.spanEncoder(for: handle, lane: .bulk, now: fixedReferenceTime.addingTimeInterval(seconds)) == nil)
            #expect(attempts.count.withLock { $0 } == expected)
        }
        try await kit.close(handle)
    }

    @Test(arguments: [true, false])
    func bulkRetryWaitDoublesToTheCap(defaultTimings: Bool) async throws {
        let handle = try await provision()
        let waits: [TimeInterval]
        if defaultTimings {
            let kits = URL(fileURLWithPath: #filePath)
                .deletingLastPathComponent()
                .deletingLastPathComponent().deletingLastPathComponent()
                .deletingLastPathComponent().deletingLastPathComponent()
            let vector = kits.appendingPathComponent("SynapseKit/Tests/Fixtures/encoder/cross_encoder_lifecycle.json")
            let values = try JSONSerialization.jsonObject(with: Data(contentsOf: vector)) as? [String: Any]
            waits = try #require(values?["retry_wait_seconds_by_consecutive_failure"] as? [Double])
        } else {
            await kit.setCrossEncoderTimings(CrossEncoderTimings(retryStartSeconds: 1, retryCapSeconds: 4))
            waits = [1, 2, 4, 4]
        }
        var now = fixedReferenceTime
        #expect(await kit.spanEncoder(for: handle, lane: .bulk, now: now) == nil)
        for (index, wait) in waits.enumerated() {
            now.addTimeInterval(wait)
            #expect(await kit.spanEncoder(for: handle, lane: .bulk, now: now.addingTimeInterval(-1)) == nil)
            #expect(attempts.count.withLock { $0 } == index + 1)
            #expect(await kit.spanEncoder(for: handle, lane: .bulk, now: now) == nil)
            #expect(attempts.count.withLock { $0 } == index + 2)
        }
        try await kit.close(handle)
    }

    @Test func bulkLoadSuccessClearsTheRetry() async throws {
        let handle = try await provision(failures: 1)
        #expect(await kit.spanEncoder(for: handle, lane: .bulk, now: fixedReferenceTime) == nil)
        let loaded = try #require(await kit.spanEncoder(for: handle, lane: .bulk, now: fixedReferenceTime.addingTimeInterval(30)))
        guard case .loaded = await kit.bulkSpanEncoders[handle] else {
            Issue.record("expected a loaded slot")
            try await kit.close(handle)
            return
        }
        let later = await kit.spanEncoder(for: handle, lane: .bulk, now: fixedReferenceTime.addingTimeInterval(3600))
        let first = try #require(unwatchedSpanEncoder(loaded) as? ScriptedSpanEncoder)
        #expect(first === (unwatchedSpanEncoder(later) as? ScriptedSpanEncoder))
        #expect(attempts.count.withLock { $0 } == 2)
        try await kit.close(handle)
    }

    @Test func closeClearsTheBulkRetry() async throws {
        let handle = try await provision()
        #expect(await kit.spanEncoder(for: handle, lane: .bulk, now: fixedReferenceTime) == nil)
        #expect(attempts.count.withLock { $0 } == 1)
        try await kit.close(handle)
        #expect(await kit.bulkSpanEncoders[handle] == nil)
        await kit.setModelDirectoryResolver(SpyResolver())
        let reopened = try await kit.open(storage: try sqliteStorageAt(url), owner: owner, now: fixedReferenceTime)
        #expect(reopened == handle)
        await kit.registerSpanEncoder(ScriptedSpanEncoder(), for: reopened)
        await kit.setModelDirectoryResolver(FixedDirectoryResolver(directory: TestScratch.directory))
        #expect(await kit.spanEncoder(for: reopened, lane: .bulk, now: fixedReferenceTime) == nil)
        #expect(attempts.count.withLock { $0 } == 2)
        try await kit.close(reopened)
    }
}
