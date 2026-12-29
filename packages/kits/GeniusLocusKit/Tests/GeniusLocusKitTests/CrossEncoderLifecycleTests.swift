// CrossEncoderLifecycleTests.swift
// The cross encoder lane at open, its retry schedule and its idle release
// (CrossEncoder trait builds only); design notes in EncoderActivationTests.swift.

import Testing
import Foundation
import LocusKit
import CorpusKit
import GeniusLocusKitTestSupport
@testable import GeniusLocusKit

#if MOOTX01_CROSS_ENCODER
/// A pair scorer that is only loaded and reported, never asked to score.
private struct LoadedPairScorer: PairScorer {
    let profile = CrossEncoderProfile.minilmL6
    let backend = "test-double"
    func score(query: String, spans: [String]) async throws -> [Float] { spans.map { _ in 0 } }
    func computePlacement() async -> ComputePlacement? { .neuralEngine }
}

/// Points the cross model at one fixed directory and finds nothing else.
private struct FixedCrossDirectoryResolver: ModelDirectoryResolving {
    let directory: URL
    func encoderModelDirectory(for modelID: String) -> URL? {
        modelID == CrossEncoderProfile.minilmL6.modelID ? directory : nil
    }
}

private struct SeamFailure: Error {}

@Suite("Encoder activation — the cross encoder lifecycle", .serialized, .scratchDirectory)
struct CrossEncoderLifecycleTests {

    private static let t0 = Date(timeIntervalSince1970: 1_790_000_000)
    private static let profile = CrossEncoderProfile.minilmL6

    /// An estate opened through the activation `wireSubstores` runs.
    private func open(_ kit: GeniusLocusKit, _ name: String) async throws -> EstateHandle {
        let url = scratchURL(prefix: "glk-encoder-act")
        return try await kit.provision(newDatabase: try newEstateDatabase(at: url), storage: try sqliteStorageAt(url),
                                       owner: OwnerCredentials(ownerIdentifier: name),
                                       params: glkParams(estateName: name), now: Self.t0)
    }

    private func crossReport(_ kit: GeniusLocusKit, _ handle: EstateHandle) async -> EncoderPlacementReport? {
        await kit.encoderPlacements(for: handle).first { $0.kind == .cross }
    }

    private func notLoaded(_ why: String?) -> EncoderPlacementReport {
        EncoderPlacementReport(kind: .cross, lane: .recall, modelID: Self.profile.modelID,
                               requestedUnit: .neuralEngine, unit: .notLoaded, fallbackReason: why)
    }

    /// Lane at open, model present: the check passed, the lane is on and idle
    /// (not-loaded, no reason) and nothing was loaded. Twin of Rust
    /// `open_with_the_model_present_is_lane_on_and_loads_nothing`.
    @Test("open with the cross model present is lane on and loads nothing")
    func openWithTheModelPresent() async throws {
        let kit = GeniusLocusKit()
        await kit.setModelDirectoryResolver(FixedCrossDirectoryResolver(directory: TestScratch.directory))
        let handle = try await open(kit, "cross-open-on")
        #expect(await kit.crossEncoderLaneState(for: handle) == .on)
        #expect(await crossReport(kit, handle) == notLoaded(nil))
        #expect(await kit.isPairScorerRegistered(for: handle) == false)
        #expect(await kit.crossEncoderLaneLine(for: handle)
            == "mootx01 cross encoder: estate \(handle.estateUUID.uuidString.lowercased()) lane on (\(Self.profile.modelID) checked, loads on first rerank)")
        try await kit.close(handle)
    }

    /// Lane at open, model missing: lane off at open, `model_unavailable`.
    /// Twin of Rust `open_with_the_model_missing_is_lane_off`.
    @Test("open with the cross model missing is lane off")
    func openWithTheModelMissing() async throws {
        let kit = GeniusLocusKit()
        await kit.setModelDirectoryResolver(NilModelDirectoryResolver())
        let handle = try await open(kit, "cross-open-missing")
        #expect(await kit.crossEncoderLaneState(for: handle) == .off)
        #expect(await crossReport(kit, handle) == notLoaded(CrossEncoderStage.Reason.modelUnavailable))
        #expect(await kit.crossEncoderLaneLine(for: handle)
            == "mootx01 cross encoder: estate \(handle.estateUUID.uuidString.lowercased()) lane off (\(Self.profile.modelID) model_unavailable; off until the model is installed)")
        if case .unavailable(let reason) = await kit.pairScorer(profile: Self.profile, for: handle, now: Self.t0) {
            #expect(reason == CrossEncoderStage.Reason.modelUnavailable)
        } else {
            Issue.record("a lane that is off must not load")
        }
        try await kit.close(handle)
    }

    /// Lane at open, both assets of the two-asset export present
    /// (`<artifactName>-embed.aimodel`, `<artifactName>-encode.aimodel`) but
    /// the vocabulary hash does not match the pinned one, so the production
    /// resolver's integrity check is what turns the lane off. Twin of Rust
    /// `open_with_a_model_that_mismatches_its_hash_is_lane_off`.
    @Test("open with a cross model that mismatches its hash is lane off")
    func openWithAMismatchedModel() async throws {
        let root = scratchURL(prefix: "glk-encoder-act")
        let directory = root.appendingPathComponent("models/\(Self.profile.modelID)", isDirectory: true)
        // The asset names are spelled out from the public artifactName: the
        // CorpusKit type that builds them (CoreAITwoAssetNames) is internal.
        for asset in [Self.profile.artifactName + "-embed.aimodel", Self.profile.artifactName + "-encode.aimodel"] {
            try FileManager.default.createDirectory(at: directory.appendingPathComponent(asset, isDirectory: true),
                                                    withIntermediateDirectories: true)
        }
        try Data("not the pinned vocabulary".utf8).write(to: directory.appendingPathComponent("vocab.txt"))
        let kit = GeniusLocusKit()
        await kit.setModelDirectoryResolver(BundledModelDirectoryResolver(dataDirectory: root))
        let handle = try await open(kit, "cross-open-mismatch")
        #expect(await kit.crossEncoderLaneState(for: handle) == .off)
        #expect(await crossReport(kit, handle) == notLoaded(CrossEncoderStage.Reason.modelUnavailable))
        try await kit.close(handle)
    }

    /// After a failed load: temporarily unavailable (not off), reranking is
    /// skipped, and the wait before each retry follows the doubling schedule
    /// to the cap, read off the injected clock. A later success clears it.
    /// Twin of Rust `failed_load_follows_the_retry_schedule_and_a_later_success_clears_it`.
    @Test("a failed cross load follows the retry schedule and a later success clears it")
    func failedLoadFollowsTheRetrySchedule() async throws {
        final class Counter: @unchecked Sendable {
            let lock = NSLock(); var attempts = 0; var healthy = false
        }
        let counter = Counter()
        let kit = GeniusLocusKit()
        await kit.setModelDirectoryResolver(FixedCrossDirectoryResolver(directory: TestScratch.directory))
        let handle = try await open(kit, "cross-retry")
        // 10 s start, 40 s cap: waits 10, 20, 40, 40.
        await kit.setCrossEncoderTimings(CrossEncoderTimings(
            idleUnloadSeconds: 1_000, retryStartSeconds: 10, retryCapSeconds: 40))
        await kit.installPairScorerMaker { _, _, _ in
            let healthy = counter.lock.withLock {
                counter.attempts += 1
                return counter.healthy
            }
            if healthy { return LoadedPairScorer() }
            throw SeamFailure()
        }
        // (clock, attempts after the call): a failure at 0 waits 10 s; the call at 9.999 is skipped;
        // 10 retries and waits 20 s; 29.999 skipped; 30 retries and waits 40 s;
        // 69.999 skipped; 70 retries and waits 40 s (capped, not 80 s); 109.999 skipped.
        for (clock, expected) in [(0.0, 1), (9.999, 1), (10.0, 2), (29.999, 2), (30.0, 3), (69.999, 3), (70.0, 4), (109.999, 4)] {
            let outcome = await kit.pairScorer(profile: Self.profile, for: handle, now: Self.t0.addingTimeInterval(clock))
            guard case .unavailable(let reason) = outcome else { Issue.record("clock \(clock): must be skipped"); continue }
            #expect(reason == CrossEncoderStage.Reason.temporarilyUnavailable, "clock \(clock)")
            #expect(counter.attempts == expected, "attempts at clock \(clock)")
            #expect(await kit.crossEncoderLaneState(for: handle) == .temporarilyUnavailable)
            #expect(await crossReport(kit, handle) == notLoaded(CrossEncoderStage.Reason.temporarilyUnavailable))
        }
        counter.lock.withLock { counter.healthy = true }
        guard case .loaded(_, let cold) = await kit.pairScorer(profile: Self.profile, for: handle, now: Self.t0.addingTimeInterval(110)) else {
            Issue.record("the retry must load"); return
        }
        #expect(cold, "the retry that succeeds is a cold load")
        #expect(await kit.crossEncoderLaneState(for: handle) == .on)
        #expect(await crossReport(kit, handle)?.unit == .neuralEngine)
        try await kit.close(handle)
    }

    /// After the idle time with no rerank the scorer is released (lane still
    /// on, idle) and the next rerank loads it again; a rerank in progress
    /// holds it; a scorer a host registered is never released. Twin of Rust
    /// `idle_release_then_reload_on_the_next_rerank`.
    @Test("an idle cross encoder is released and reloaded by the next rerank")
    func idleReleaseThenReload() async throws {
        final class Loads: @unchecked Sendable { let lock = NSLock(); var count = 0 }
        let loads = Loads()
        let kit = GeniusLocusKit()
        await kit.setModelDirectoryResolver(FixedCrossDirectoryResolver(directory: TestScratch.directory))
        let handle = try await open(kit, "cross-idle")
        await kit.setCrossEncoderTimings(CrossEncoderTimings(
            idleUnloadSeconds: 100, retryStartSeconds: 10, retryCapSeconds: 40))
        await kit.installPairScorerMaker { _, _, _ in
            loads.lock.withLock { loads.count += 1 }
            return LoadedPairScorer()
        }
        func at(_ seconds: TimeInterval) -> Date { Self.t0.addingTimeInterval(seconds) }
        guard case .loaded(_, true) = await kit.pairScorer(profile: Self.profile, for: handle, now: at(0)) else {
            Issue.record("the first rerank loads"); return
        }
        guard case .loaded(_, false) = await kit.pairScorer(profile: Self.profile, for: handle, now: at(50), holding: true) else {
            Issue.record("a resident scorer is not loaded again"); return
        }
        // Idle is counted from the last rerank (50 s). The held rerank blocks a release even past the idle time.
        await kit.releaseIdleCrossEncoders(now: at(500))
        #expect(await kit.isPairScorerRegistered(for: handle), "a rerank in progress holds the scorer")
        await kit.endCrossEncoderUse(for: handle)
        await kit.releaseIdleCrossEncoders(now: at(149.999))
        #expect(await kit.isPairScorerRegistered(for: handle))
        await kit.releaseIdleCrossEncoders(now: at(150))
        #expect(await kit.isPairScorerRegistered(for: handle) == false)
        #expect(await kit.crossEncoderLaneState(for: handle) == .on)
        #expect(await crossReport(kit, handle) == notLoaded(nil))

        guard case .loaded(_, true) = await kit.pairScorer(profile: Self.profile, for: handle, now: at(150.001)) else {
            Issue.record("the rerank after a release loads again"); return
        }
        #expect(loads.lock.withLock { loads.count } == 2)

        // A registered scorer has nothing to reload from and is never released.
        await kit.registerPairScorer(LoadedPairScorer(), for: handle)
        await kit.releaseIdleCrossEncoders(now: .distantFuture.addingTimeInterval(-1))
        #expect(await kit.isPairScorerRegistered(for: handle))
        try await kit.close(handle)
    }
}
#endif
