// EstateHostTests+Support.swift (AriaResidentIntegrationTests)
//
// Shared harness for the EstateHost integration suite: the condition poll, the
// metric capture sink and the graph fixtures the first-tick tests file.

import Foundation
import Testing
import AriaMCP
import AriaResidentTestSupport
import CognitionKit
import GeniusLocusKit
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import ObserverSink
import IntellectusLib
@testable import AriaResident
import Synchronization

// Pin fixture filing independently of wall-clock dispatch and trace reads.
private let fixtureCaptureInstant = Date(timeIntervalSince1970: 1_700_000_000)

extension EstateHostTests {

    // MARK: - Harness

    /// Polls `condition` every 5 ms until it holds, for at most `timeout`.
    func waitUntil(
        timeout: Duration = .seconds(5),
        _ condition: () async -> Bool
    ) async throws {
        let deadline = ContinuousClock.now + timeout
        while !(await condition()) {
            if ContinuousClock.now >= deadline {
                Issue.record("condition not reached within \(timeout)")
                return
            }
            try await Task.sleep(for: .milliseconds(5))
        }
    }

    // MARK: - First-tick graph-analytics fixtures

    /// Captures every metric sample while it is installed as the Intellectus
    /// sink. The facade has one global sink, so a sample from any host in this
    /// process lands here too; the test narrows the samples by estate tag.
    final class MetricCapture: StatsSink, @unchecked Sendable {
        struct Metric: Sendable {
            let name: String
            let tags: [String: String]
            let ts: Double
        }
        private let buffer = Mutex<[Metric]>([])
        func receive(_ sample: StatSample) {
            if case .metric(let name, _, let tags, let ts) = sample {
                buffer.withLock { $0.append(Metric(name: name, tags: tags, ts: ts)) }
            }
        }
        var metrics: [Metric] { buffer.withLock { $0 } }
    }

    /// Files one drawer into `wing`, in room "survey", and returns its id.
    private func fileDrawer(
        _ kit: GeniusLocusKit, _ handle: EstateHandle, wing: String, content: String
    ) async throws -> String {
        let frame = CaptureFrame(
            content: content, channel: .typed, room: "survey",
            latticeAnchor: .udc("004"), addedBy: "estate-host-tests",
            embeddingModelID: "test-model-v1", wing: wing)
        return try await kit.capture(handle, frame, now: fixtureCaptureInstant).id
    }

    /// Links two drawers of one wing with a drawer-to-drawer tunnel. Both
    /// endpoints sit in `wing` and in room "survey", where they were filed.
    private func linkDrawers(
        _ kit: GeniusLocusKit, _ handle: EstateHandle, wing: String,
        _ source: String, _ target: String
    ) async throws {
        let frame = TunnelCaptureFrame(
            sourceWing: wing, sourceRoom: "survey",
            targetWing: wing, targetRoom: "survey",
            label: "relates", addedBy: "estate-host-tests",
            sourceDrawerId: source, targetDrawerId: target, kind: .references)
        _ = try await kit.captureTunnel(handle, frame, now: fixtureCaptureInstant)
    }

    /// Files `drawerCount` drawers into `wing`, then links them by `edges`, each
    /// an index pair into those drawers. Returns the drawer ids in filing order.
    func fileWing(
        _ kit: GeniusLocusKit, _ handle: EstateHandle, wing: String,
        drawerCount: Int, edges: [(Int, Int)]
    ) async throws -> [String] {
        var ids: [String] = []
        for index in 0..<drawerCount {
            ids.append(try await fileDrawer(
                kit, handle, wing: wing, content: "\(wing) drawer \(index)"))
        }
        for (a, b) in edges {
            try await linkDrawers(kit, handle, wing: wing, ids[a], ids[b])
        }
        return ids
    }

    /// The node and community counts that the host's graph-analytics scan of
    /// `wing` must emit. They come from the same recipes the host closure calls,
    /// so the test does not write structural node counts out by hand. The node
    /// count is the total size of the constellation's communities. Keystones ranks
    /// the same node set, so its count must agree.
    ///
    /// Call this before the capture is installed. The host has not started, and
    /// the sink active at this point is not the capture, so the samples these
    /// calls emit do not reach it.
    func derivedGraphShape(
        _ kit: GeniusLocusKit, _ handle: EstateHandle, wing: String
    ) async throws -> (nodes: Int, communities: Int) {
        let now = Date()
        let keystones = try await Keystones.run(
            kit: kit, handle: handle, wing: wing, topK: 100, now: now)
        let constellation = try await ConstellationLens.run(
            kit: kit, handle: handle, wing: wing, now: now)
        let nodes = constellation.communities.reduce(0) { $0 + $1.count }
        #expect(keystones.count == nodes,
                "\(wing): Keystones ranked \(keystones.count) nodes, ConstellationLens partitioned \(nodes)")
        return (nodes, constellation.communities.count)
    }

}
