// CrossEncoderStageDirectorTests+ScorerLifecycle.swift
//
// CrossEncoderStageDirectorTests: the scorer slot, concurrent cold load, bulk lane,
// close and the packaged Core AI classifier
// (suite declared in CrossEncoderStageDirectorTests.swift; fakes in CrossEncoderStageTests.swift).

import Foundation
import Testing
import LocusKit
import CorpusKit
import CorpusKitProviders
import PersistenceKit
import PersistenceKitInMemory
@testable import SynapseKit
@testable import GeniusLocusKit
import GeniusLocusKitTestSupport

extension CrossEncoderStageDirectorTests {

#if MOOTX01_CROSS_ENCODER
    @Test("two concurrent applies on an empty slot cold-load exactly once, factory called once")
    func concurrentFirstAppliesOnEmptySlot() async throws {
        let (kit, handle) = try await openEstate(owner: "ce-concurrent-empty")
        await kit.setModelDirectoryResolver(FixedDirectoryResolver(directory: URL(fileURLWithPath: "/test-model")))
        final class CallCount: @unchecked Sendable { var value = 0 }
        let counter = CallCount()
        let log = ScoreLog()
        await kit.installPairScorerMaker { _, _, _ in
            counter.value += 1
            return FakePairScorer(favored: "none", log: log, failing: false)
        }

        // Fire two concurrent applies from an empty slot.
        let results = try await withThrowingTaskGroup(of: GLKRecallResult.self) { group in
            group.addTask { try await kit.recall(handle, self.request(directive: .apply()), now: Self.t0.addingTimeInterval(3_600)) }
            group.addTask { try await kit.recall(handle, self.request(directive: .apply()), now: Self.t0.addingTimeInterval(3_600)) }
            var out: [GLKRecallResult] = []
            for try await r in group { out.append(r) }
            return out
        }
        #expect(results.count == 2)
        // Both applies complete successfully.
        for r in results {
            #expect(r.crossEncoder?.status == .applied)
        }
        // Exactly one cold load: the actor serialises the slot check+insert,
        // so only one `runCrossEncoderStage` call loads the scorer.
        let coldLoads = results.compactMap(\.crossEncoder).filter(\.coldLoad).count
        #expect(coldLoads == 1, "expected exactly one cold load, got \(coldLoads)")
        // The factory was called exactly once.
        #expect(counter.value == 1, "factory must be called exactly once for the two concurrent applies, got \(counter.value)")
    }

    /// The bulk lane (whole-pool scoring under the developer signal log)
    /// shares the recall lane's scorer while the two compute units match, and
    /// gets its own, built once, when an operator sets another bulk unit.
    @Test("the bulk lane shares the recall scorer while the units match and gets its own when they differ")
    func bulkLaneScorer() async throws {
        let (kit, handle) = try await openEstate(owner: "ce-bulk-lane")
        await kit.setModelDirectoryResolver(FixedDirectoryResolver(directory: URL(fileURLWithPath: "/test-model")))
        final class Built: @unchecked Sendable { var count = 0 }
        let built = Built()
        let log = ScoreLog()
        await kit.installPairScorerMaker { _, _, _ in
            built.count += 1
            return FakePairScorer(favored: "scorer-\(built.count)", log: log, failing: false)
        }
        func tag(_ lane: EncoderLane) async -> String? {
            guard case .loaded(let value, _) = await kit.pairScorer(profile: .minilmL6, for: handle, now: Self.t0, lane: lane) else { return nil }
            return (value as? FakePairScorer)?.favored
        }
        #expect(await tag(.recall) == "scorer-1")
        #expect(await tag(.bulk) == "scorer-1", "matching units: one scorer")
        await kit.setEncoderComputeUnits(EncoderComputeUnits(compute: .neuralEngine, bulk: .gpu))
        #expect(await tag(.bulk) == "scorer-2")
        #expect(await tag(.bulk) == "scorer-2", "built once")
        #expect(await tag(.recall) == "scorer-1")
        #expect(built.count == 2)
    }
#endif

    @Test("close drops the scorer slot")
    func closeReleases() async throws {
        // Registration lifetime does not depend on captured or indexed content.
        let (kit, handle) = try await openEstate(owner: "ce-close", drawers: 0)
        await kit.registerPairScorer(FakePairScorer(favored: "none", log: ScoreLog(), failing: false), for: handle)
        #expect(await kit.isPairScorerRegistered(for: handle))
        try await kit.close(handle)
        #expect(await kit.isPairScorerRegistered(for: handle) == false)
    }

#if MOOTX01_CROSS_ENCODER
    @Test(
        "the packaged Core AI classifier loads once through the resolver and applies (MOOT_CROSS_ENCODER_ASSETS)",
        .enabled(
            if: ProcessInfo.processInfo.environment["MOOT_CROSS_ENCODER_ASSETS"].map { !$0.isEmpty } ?? false,
            "MOOT_CROSS_ENCODER_ASSETS not set — skipping asset-gated test"
        )
    )
    func packaged() async throws {
        let root = ProcessInfo.processInfo.environment["MOOT_CROSS_ENCODER_ASSETS"]!
        let apple = URL(fileURLWithPath: root, isDirectory: true).appendingPathComponent("apple", isDirectory: true)
        guard FileManager.default.fileExists(atPath: apple.path) else {
            try #require(Bool(false), "MOOT_CROSS_ENCODER_ASSETS set but apple/ subdirectory not found at \(apple.path)")
            return
        }
        // Stage the assets in the resolver's download slot of a scratch
        // configuration directory: <scratch>/models/<modelID>/.
        let scratch = FileManager.default.temporaryDirectory
            .appendingPathComponent("ce-packaged-\(UUID().uuidString)", isDirectory: true)
        let target = scratch.appendingPathComponent("models", isDirectory: true)
            .appendingPathComponent(CrossEncoderProfile.minilmL6.modelID, isDirectory: true)
        try FileManager.default.createDirectory(at: target.deletingLastPathComponent(), withIntermediateDirectories: true)
        try FileManager.default.copyItem(at: apple, to: target)
        defer { try? FileManager.default.removeItem(at: scratch) }

        let (kit, handle) = try await openEstate(owner: "ce-packaged")
        await kit.setModelDirectoryResolver(BundledModelDirectoryResolver(dataDirectory: scratch))
        let first = try await kit.recall(handle, request(directive: .apply()), now: Self.t0.addingTimeInterval(3_600))
        let report = try #require(first.crossEncoder)
        #expect(report.status == .applied, "\(report)")
        #expect(report.backend == "coreai")
        #expect(report.coldLoad)
        #expect(report.scored == report.head)
        #expect(first.hits.count == 20)
        let second = try await kit.recall(handle, request(directive: .apply()), now: Self.t0.addingTimeInterval(3_600))
        #expect(second.crossEncoder?.status == .applied)
        #expect(second.crossEncoder?.coldLoad == false)
        #expect(second.hits.map(\.id) == first.hits.map(\.id))
        let bypass = try await kit.recall(handle, request(directive: .bypass()), now: Self.t0.addingTimeInterval(3_600))
        #expect(bypass.crossEncoder?.status == .bypassed)
    }
#endif
}
