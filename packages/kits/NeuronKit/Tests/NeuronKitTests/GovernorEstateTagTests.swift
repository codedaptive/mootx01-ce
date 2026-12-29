// GovernorEstateTagTests.swift
//
// Swift twin of packages/kits/NeuronKit/rust/tests/governor_estate_tag_tests.rs
// (K-579, ruling S-68).
//
// The estate identity text on the governor's telemetry and on the topology
// snapshot storage key is the uppercase hyphenated UUID that `UUID.uuidString`
// renders. S-57 fixes that text for the `estate` tag; S-68 extends it to the
// topology snapshot storage key in both ports. Each tag and key assertion compares
// with the pinned literal, not with `uuidString` alone, so a case change in either
// port fails here even when the code and its comparison move together.
//
//   T1  centralityProducerTagsScoreWithUppercaseEstateUUID
//         AutonomicGovernor.graphCentralityScan    centrality.score `estate` tag
//   T2  topologyDutyTagsAndStorageKeyAreUppercaseEstateUUID
//         AutonomicGovernor.topologySnapshotDuty   handler storage key, and the
//                                                  centrality.score and
//                                                  community.assignment `estate` tags
//
// ISOLATION
// Fake inputs and sinks are built without the singleton lock. Each test holds
// withIntellectusLock while installing the sink, enabling monitoring, running the
// duty and inspecting its samples, then restores the (disabled, NoOpSink)
// defaults on exit. The suite is .serialized, so tests in
// this file never overlap each other. Inputs come from a fake substrate; no estate
// is opened.

import Foundation
import Testing
import IntellectusLib
@testable import NeuronKit

/// Records every metric sample it receives. Thread-safe via NSLock, because the
/// governor duties report from their own tasks.
private final class EstateTagCaptureSink: StatsSink, @unchecked Sendable {
    private let lock = NSLock()
    private var samples: [StatSample] = []

    func receive(_ sample: StatSample) {
        lock.lock(); defer { lock.unlock() }
        samples.append(sample)
    }

    /// The `estate` tag of every metric sample named `name`, in arrival order.
    /// A sample without the tag reads as "", which no estate text matches, so a
    /// missing tag fails the assertion rather than passing it.
    func estateTags(named name: String) -> [String] {
        lock.lock(); defer { lock.unlock() }
        return samples.compactMap { sample in
            if case let .metric(n, _, tags, _) = sample, n == name { return tags["estate"] ?? "" }
            return nil
        }
    }
}

/// Collects the storage keys a topology snapshot handler receives. An actor,
/// because the handler is `@Sendable` and runs on the duty's own task.
private actor StorageKeyRecorder {
    private(set) var keys: [String] = []

    func record(_ key: String) {
        keys.append(key)
    }
}

/// The estate identity both tests pin: the uppercase hyphenated text that
/// `UUID.uuidString` renders. It is a literal rather than a value derived from
/// `uuidString`, so the assertions fail if the rendered case ever changes. The
/// same text is the S-57 telemetry tag and the S-68 snapshot storage key.
private let pinnedEstateText = "6BA7B810-9DAD-11D1-80B4-00C04FD430C8"

/// Restores global Intellectus state to (disabled, NoOpSink). Every test calls it
/// through defer, so a throwing test still leaves the singleton clean.
private func restoreEstateTagIntellectusDefaults() {
    Intellectus.setEnabled(false)
    Intellectus.install(sink: NoOpSink.shared)
}

@Suite("Governor estate tag and storage key (S-68, K-579)", .serialized)
struct GovernorEstateTagTests {

    /// T1. The graph-centrality producer's `centrality.score` carries the uppercase
    /// hyphenated estate UUID in its `estate` tag.
    ///
    /// One live drawer gives the producer a graph to score. Its `centrality.score`
    /// samples come from EigenvalueCentrality.compute, which emits on each of its
    /// iterating return paths. A one-node graph iterates, so it emits. Only an empty
    /// graph returns before the emit.
    ///
    /// The producer is called directly rather than through `tick()`. graphCentralityScan
    /// spawns no duty task, so its samples are in the capture when the call returns.
    /// The tick wiring is covered by the Rust twin.
    @Test("T1: graphCentralityScan tags centrality.score with the uppercase hyphenated estate UUID")
    func centralityProducerTagsScoreWithUppercaseEstateUUID() async throws {
        let sink = EstateTagCaptureSink()
        let fake = FakeGovernorGraphSubstrate(
            estateUUID: try #require(UUID(uuidString: pinnedEstateText)))
        await fake.addDrawer(id: "d1")

        try await withIntellectusLock {
            Intellectus.install(sink: sink)
            Intellectus.setEnabled(true)
            defer { restoreEstateTagIntellectusDefaults() }

            try await AutonomicGovernor.graphCentralityScan(
                substrate: fake.substrate, now: Date(timeIntervalSince1970: 1_000_000))

            let tags = sink.estateTags(named: "centrality.score")

            // The pin must have reached the substrate, or the tag assertion proves nothing.
            #expect(fake.estateUUID.uuidString == pinnedEstateText,
                "the substrate's estate must be the pinned estate \(pinnedEstateText); got \(fake.estateUUID.uuidString)")
            #expect(!tags.isEmpty,
                "setup: the centrality producer must emit centrality.score for one live drawer")
            #expect(tags.allSatisfy { $0 == pinnedEstateText },
                "centrality.score estate tag must be the uppercase hyphenated estate UUID (36 characters, no lowercase hex); got \(tags)")
        }
    }

    /// T2. The topology snapshot duty keys its snapshot by the uppercase hyphenated
    /// estate UUID, and its `centrality.score` and `community.assignment` samples
    /// carry the same text in their `estate` tag.
    ///
    /// Two drawers and one tunnel make the graph non-trivial. community.assignment is
    /// emitted only when the adjacency has positive total weight
    /// (CommunityDetection.detectFull returns before its emit otherwise), so an
    /// edgeless graph cannot exercise that metric.
    ///
    /// With no fingerprint supplied the duty always computes, so the handler runs
    /// exactly once and nothing is skipped. No other call in this test runs the graph
    /// analytics, so this duty call is the only source of centrality.score and
    /// community.assignment.
    @Test("T2: topologySnapshotDuty keys the snapshot and tags its metrics with the uppercase hyphenated estate UUID")
    func topologyDutyTagsAndStorageKeyAreUppercaseEstateUUID() async throws {
        let sink = EstateTagCaptureSink()
        let fake = FakeGovernorGraphSubstrate(
            estateUUID: try #require(UUID(uuidString: pinnedEstateText)))
        let first = await fake.addDrawer(id: "d1")
        let second = await fake.addDrawer(id: "d2")
        await fake.addTunnel(from: first.id, to: second.id)

        let recorder = StorageKeyRecorder()

        try await withIntellectusLock {
            Intellectus.install(sink: sink)
            Intellectus.setEnabled(true)
            defer { restoreEstateTagIntellectusDefaults() }

            _ = try await AutonomicGovernor.topologySnapshotDuty(
                substrate: fake.substrate, now: Date(timeIntervalSince1970: 1_000_000),
                handler: { key, _, _, _ in await recorder.record(key) })

            let keys = await recorder.keys
            let centrality = sink.estateTags(named: "centrality.score")
            let community = sink.estateTags(named: "community.assignment")

            // The pin must have reached the substrate, or the key and tag assertions prove nothing.
            #expect(fake.estateUUID.uuidString == pinnedEstateText,
                "the substrate's estate must be the pinned estate \(pinnedEstateText); got \(fake.estateUUID.uuidString)")

            // Setup: the handler fires exactly once for this call, so the key checks
            // below read a real storage key.
            #expect(keys.count == 1,
                "setup: topologySnapshotDuty with no fingerprint must call the handler once; got \(keys.count) calls")

            // The storage key is the substrate's uuidString, and that text is the pinned
            // uppercase literal. Both comparisons are kept so a divergence between the
            // key and the substrate shows up on its own line.
            #expect(keys == [fake.estateUUID.uuidString],
                "the topology snapshot storage key must be the substrate's estate uuidString; got \(keys)")
            #expect(keys == [pinnedEstateText],
                "the topology snapshot storage key must be the uppercase hyphenated estate UUID (S-68); got \(keys)")

            #expect(!centrality.isEmpty,
                "setup: the topology duty must emit centrality.score for a non-trivial graph")
            #expect(!community.isEmpty,
                "setup: the topology duty must emit community.assignment for a graph with a tunnel edge")
            #expect(centrality.allSatisfy { $0 == pinnedEstateText },
                "centrality.score estate tag must be the uppercase hyphenated estate UUID; got \(centrality)")
            #expect(community.allSatisfy { $0 == pinnedEstateText },
                "community.assignment estate tag must be the uppercase hyphenated estate UUID; got \(community)")
        }
    }
}
