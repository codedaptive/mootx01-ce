// LocusKitTelemetrySuite+MetricTimestampSupport.swift
// The §9 metric timestamp fixtures and assertions of LocusKitTelemetrySuite.

import Foundation
import IntellectusLib
import PersistenceKit
import PersistenceKitInMemory
import SubstrateTypes
import Testing
@testable import LocusKit

extension LocusKitTelemetrySuite {
    // MARK: - Metric timestamp fixtures (§9)

    /// A SQLite-backed store with one wing ("wing-tel") holding one room ("room-tel"),
    /// so the wing and wing/room reads resolve through the node tree. `roomNodeID` is
    /// the parentNodeId that drawers filed under the room carry.
    struct TreeFixture {
        let store: DrawerStore
        let roomNodeID: String
    }

    static func makeTreeFixture() async throws -> TreeFixture {
        let storage = TestStorage.sqlite(TestStorage.tempURL())
        let store = try await DrawerStore(storage: storage, now: Date())
        let nodes = NodeStore(storage: storage)
        let epoch = Date(timeIntervalSince1970: 1_000_000)
        let root = try await nodes.createRoot(displayName: "Estate", now: epoch)
        let wing = try await nodes.createNode(displayName: "wing-tel", parentId: root.id, now: epoch)
        let room = try await nodes.createNode(displayName: "room-tel", parentId: wing.id, now: epoch)
        return TreeFixture(store: store, roomNodeID: room.id.uuidString)
    }

    /// A drawer filed under the fixture's room. `filedAt` is fixed so the fixture never
    /// depends on the wall clock.
    static func treeDrawer(_ label: String, under roomNodeID: String) -> Drawer {
        Drawer(
            id: TestStorage.tid(label),
            content: "telemetry timestamp content \(label)",
            parentNodeId: roomNodeID,
            addedBy: "newton",
            filedAt: Date(timeIntervalSince1970: 1_000_000),
            embeddingModelID: "test-model-v1"
        )
    }

    /// Installs a fresh sink, enables monitoring, and runs one read. Returns the sink
    /// with the wall-clock window [before, after] the read ran in, in epoch seconds.
    /// A fresh sink per read keeps two reads that share a query label from being
    /// counted together. The caller's `defer { resetIntellectus() }` restores state.
    static func recordRead(_ read: () async throws -> Void) async throws
        -> (sink: CapturingSink, before: Double, after: Double) {
        let sink = CapturingSink()
        Intellectus.install(sink: sink)
        Intellectus.setEnabled(true)
        let before = Date().timeIntervalSince1970
        try await read()
        let after = Date().timeIntervalSince1970
        return (sink, before, after)
    }

    /// For one read's samples carrying `query`, asserts that each named metric was emitted
    /// exactly once for `estateTag` and that its ts lies inside the read's window.
    static func expectQueryWindow(_ window: (sink: CapturingSink, before: Double, after: Double),
                                  names: [String], estateTag: String, query: String, verb: String) {
        for name in names {
            let samples = window.sink.metrics(named: name, forEstate: estateTag).filter { sample in
                guard case let .metric(_, _, tags, _) = sample else { return false }
                return tags["query"] == query
            }
            #expect(samples.count == 1,
                    "\(verb) must emit exactly one \(name) with query=\(query) for estate \(estateTag); got \(samples.count)")
            guard let first = samples.first, case let .metric(_, _, _, ts) = first else {
                Issue.record("\(verb): no \(name) sample with query=\(query) for estate \(estateTag)")
                continue
            }
            #expect(ts >= window.before && ts <= window.after,
                    "\(verb): \(name) ts must be wall-clock epoch seconds in [\(window.before), \(window.after)]; got \(ts)")
        }
    }

    /// Asserts that exactly one metric named `name` exists for `estateTag` and that its ts
    /// equals `expected` exactly. `source` names where the expected ts comes from, so a
    /// failure message says which value the metric should have carried.
    static func expectSingleMetricTs(_ sink: CapturingSink, name: String, estateTag: String,
                                     ts expected: Double, source: String, verb: String) {
        let metrics = sink.metrics(named: name, forEstate: estateTag)
        #expect(metrics.count == 1,
                "\(verb) must emit exactly one \(name) metric for estate \(estateTag); got \(metrics.count)")
        guard let first = metrics.first, case let .metric(_, _, _, ts) = first else {
            Issue.record("\(verb): no .metric sample named \(name) for estate \(estateTag)")
            return
        }
        #expect(ts == expected,
                "\(verb): \(name) ts must equal \(source) (\(expected)); got \(ts)")
    }
}
