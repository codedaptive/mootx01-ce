// CallerTimeTelemetryTests.swift
//
// V7, V8, V9 of the neuron-determinism-callers contract: every telemetry
// timestamp an emitting entry point writes is the caller's `now`, never the
// wall clock.
//
//   V7  bradleyTerry(outcomes:now:)                   bt_update, competitor_count
//   V8  NeuronKit.learnedPreference(records:now:)     bt_update (one bradleyTerry call)
//   V9  hybridRecall(_:source:now:...)                recall latency_ms, candidate_count, result_count
//                                                     (and their `estate` tag, S-57), over a fake
//                                                     HybridRecallSource; the public
//                                                     hybridRecall(_:handle:on:now:...) delegates to it
//
// ISOLATION
// Non-emitting inputs and sinks are built before withIntellectusLock. Each
// exclusive section installs the sink, enables monitoring, runs the call under
// test, inspects its samples, and restores the (disabled, NoOpSink) defaults
// on exit. The suite is .serialized, so tests in
// this file never overlap each other either.

import Foundation
import Testing
import IntellectusLib
import GeniusLocusKit
import LocusKit
@testable import NeuronKit

private let captureNow = Date(timeIntervalSince1970: 1_700_000_000)

/// Records every metric sample it receives. Thread-safe via NSLock, because
/// emitting entry points may report from any task.
private final class CallerTimeSink: StatsSink, @unchecked Sendable {
    private let lock = NSLock()
    private var samples: [StatSample] = []

    func receive(_ sample: StatSample) {
        lock.lock(); defer { lock.unlock() }
        samples.append(sample)
    }

    /// Timestamps of every metric sample named `name`, in arrival order.
    func timestamps(named name: String) -> [Double] {
        lock.lock(); defer { lock.unlock() }
        return samples.compactMap { sample in
            if case let .metric(n, _, _, ts) = sample, n == name { return ts }
            return nil
        }
    }

    /// The `estate` tag of every metric sample named `name`, in arrival order.
    /// A sample without the tag reads as "", which no estate text matches.
    func estateTags(named name: String) -> [String] {
        lock.lock(); defer { lock.unlock() }
        return samples.compactMap { sample in
            if case let .metric(n, _, tags, _) = sample, n == name { return tags["estate"] ?? "" }
            return nil
        }
    }
}

/// The estate identity the V9 test pins, as uppercase hyphenated text. This is the
/// rendering `UUID.uuidString` produces, and the S-57 ruling fixes it for the
/// `estate` tag on NeuronKit emission samples. The Rust port must render the same text.
private let pinnedEstateText = "6BA7B810-9DAD-11D1-80B4-00C04FD430C8"

/// Thrown by the V9 fake source's scored read, which V9 never requests.
private struct UnexpectedScoredRecall: Error {}

/// Restores global Intellectus state to (disabled, NoOpSink). Every test calls
/// it through defer, so a throwing test still leaves the singleton clean.
private func restoreIntellectusDefaults() {
    Intellectus.setEnabled(false)
    Intellectus.install(sink: NoOpSink.shared)
}

@Suite("CallerTime telemetry (neuron-determinism-callers V7-V9)", .serialized)
struct CallerTimeTelemetryTests {

    // MARK: - Infrastructure (V9 recall source)

    /// A recall source with no estate: the pinned identity, spec-default tuning,
    /// every preference at its default (chest diversity off), and two frame-lane drawers so
    /// hybridRecall has candidates to rank. V9 passes no scored lane, so the
    /// scored read fails the test if it is reached.
    private func makeSource(pinnedEstate: String) throws -> HybridRecallSource {
        let estateUUID = try #require(UUID(uuidString: pinnedEstate))
        let drawers = ["caller-time recall content A", "caller-time recall content B"].map {
            Drawer(
                content: $0,
                parentNodeId: "caller-time-room",
                addedBy: "caller-time-telemetry-test",
                filedAt: captureNow,
                embeddingModelID: "test-model-v1")
        }
        return HybridRecallSource(
            estateUUID: estateUUID,
            provisionedRecallTuning: { .default },
            provisionedPreference: { $0.defaultValue },
            recallFrame: { _ in drawers },
            recallScored: { _ in throw UnexpectedScoredRecall() })
    }

    // MARK: - V7 bradleyTerry

    @Test("V7: bradleyTerry stamps bt_update and competitor_count with the caller's now")
    func bradleyTerryStampsCallerNow() async throws {
        let sink = CallerTimeSink()
        // Strongly connected circular graph so the MLE is finite.
        let outcomes = [
            PairwiseOutcome(winner: "A", loser: "B", count: 3),
            PairwiseOutcome(winner: "B", loser: "C", count: 2),
            PairwiseOutcome(winner: "C", loser: "A", count: 1),
        ]

        try await withIntellectusLock {
            Intellectus.install(sink: sink)
            Intellectus.setEnabled(true)
            defer { restoreIntellectusDefaults() }

            _ = try bradleyTerry(outcomes: outcomes, now: Date(timeIntervalSince1970: 1_000_000))

            #expect(sink.timestamps(named: "neuronkit.tournament.bt_update") == [1_000_000.0],
                "bt_update must carry the caller's now, not the wall clock")
            #expect(sink.timestamps(named: "neuronkit.tournament.competitor_count") == [1_000_000.0],
                "competitor_count must carry the caller's now, not the wall clock")
        }
    }

    // MARK: - V8 learnedPreference

    @Test("V8: learnedPreference stamps bt_update with the caller's now")
    func learnedPreferenceStampsCallerNow() async throws {
        let sink = CallerTimeSink()
        let records: [(label: String, endorsements: Int, dismissals: Int)] = [
            (label: "room-a", endorsements: 3, dismissals: 1),
            (label: "room-b", endorsements: 0, dismissals: 2),
        ]

        try await withIntellectusLock {
            Intellectus.install(sink: sink)
            Intellectus.setEnabled(true)
            defer { restoreIntellectusDefaults() }

            _ = try NeuronKit.learnedPreference(
                records: records,
                now: Date(timeIntervalSince1970: 1_000_000))

            // learnedPreference calls bradleyTerry once, so exactly one bt_update.
            #expect(sink.timestamps(named: "neuronkit.tournament.bt_update") == [1_000_000.0],
                "learnedPreference's bt_update must carry the caller's now")
        }
    }

    // MARK: - V9 hybridRecall

    @Test("V9: hybridRecall stamps its recall samples in epoch seconds from the caller's now")
    func hybridRecallStampsRecallSamplesInEpochSeconds() async throws {
        let sink = CallerTimeSink()
        let source = try makeSource(pinnedEstate: pinnedEstateText)

        try await withIntellectusLock {
            Intellectus.install(sink: sink)
            Intellectus.setEnabled(true)
            defer { restoreIntellectusDefaults() }

            _ = try await hybridRecall(
                RecallFrame(filterChain: [.currentlyBelieve], limit: 50),
                source: source,
                now: Date(timeIntervalSince1970: 1_000_000))

            #expect(sink.timestamps(named: "neuronkit.recall.latency_ms") == [1_000_000.0],
                "recall latency_ms must carry the caller's now")
            #expect(sink.timestamps(named: "neuronkit.recall.candidate_count") == [1_000_000.0],
                "recall candidate_count must carry the caller's now")
            #expect(sink.timestamps(named: "neuronkit.recall.result_count") == [1_000_000.0],
                "recall result_count must carry the caller's now")

            // S-57: the `estate` tag is the estate's uppercase hyphenated uuidString.
            // The pin must have reached the source, or the tags below prove nothing.
            #expect(source.estateUUID.uuidString == pinnedEstateText,
                "the source's estate must be the pinned estate \(pinnedEstateText); got \(source.estateUUID.uuidString)")
            #expect(sink.estateTags(named: "neuronkit.recall.latency_ms") == [pinnedEstateText],
                "recall latency_ms estate tag must be the uppercase hyphenated estate uuidString")
            #expect(sink.estateTags(named: "neuronkit.recall.candidate_count") == [pinnedEstateText],
                "recall candidate_count estate tag must be the uppercase hyphenated estate uuidString")
            #expect(sink.estateTags(named: "neuronkit.recall.result_count") == [pinnedEstateText],
                "recall result_count estate tag must be the uppercase hyphenated estate uuidString")
        }
    }
}
