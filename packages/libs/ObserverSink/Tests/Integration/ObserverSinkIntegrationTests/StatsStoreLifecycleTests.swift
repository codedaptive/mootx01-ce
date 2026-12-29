// StatsStoreLifecycleTests.swift
//
// Lifecycle tests for StatsStore (created -> opened -> closed) and for how
// PersistenceStatsSink reports a store that refuses I/O because it is not
// open. These are six of the seven cases of OBSERVERSINK_SPEC §9 item 18; the
// fifth (vector 5, the predicate case `notOpenRefusalIsIdentified`) is in the
// unit target's StatsStoreLifecycleUnitTests.swift. The Rust port carries the same cases
// under snake_case names (the close case under the name the SPEC gives).

import Testing
import Foundation
import IntellectusLib
import PersistenceKit
@testable import ObserverSink

// MARK: - Helpers

/// Create a fresh temporary SQLite URL for each test.
private func makeTempURL() -> URL {
    let tmp = FileManager.default.temporaryDirectory
        .appendingPathComponent("observer-sink-lifecycle-\(UUID().uuidString)", isDirectory: true)
    try? FileManager.default.createDirectory(at: tmp, withIntermediateDirectories: true)
    return tmp.appendingPathComponent("stats.sqlite")
}

/// Run `body` and require it to throw exactly the not-open refusal:
/// `StorageError.backendUnavailable(reason: StatsStore.notOpenReason)`,
/// recognised by `StatsStore.isNotOpenRefusal`.
private func expectNotOpenRefusal(
    _ label: String,
    _ body: () async throws -> Void
) async {
    do {
        try await body()
        Issue.record("\(label): expected the not-open refusal, but the call succeeded")
    } catch {
        #expect(StatsStore.isNotOpenRefusal(error), "\(label): isNotOpenRefusal is false for \(error)")
        #expect(
            error as? StorageError == .backendUnavailable(reason: StatsStore.notOpenReason),
            "\(label): wrong error \(error)"
        )
    }
}

/// Poll `condition` every 10 ms until it holds or 2 s pass. The sink writes
/// through unstructured Tasks and exposes no drain seam, so tests wait on the
/// observable outcome with a bounded deadline instead of a fixed sleep.
private func waitUntil(_ condition: () async throws -> Bool) async throws -> Bool {
    for _ in 0..<200 {
        if try await condition() { return true }
        try await Task.sleep(nanoseconds: 10_000_000)
    }
    return try await condition()
}

// MARK: - Suite

@Suite("StatsStore lifecycle")
struct StatsStoreLifecycleTests {

    /// Vector 1: before open(), every public I/O method refuses, and the
    /// refused insert writes nothing.
    @Test func everyPublicIoMethodRefusesBeforeOpen() async throws {
        let store = try StatsStore(url: makeTempURL())
        let now = Date(timeIntervalSince1970: 1_700_000_000)

        // isMonitoringEnabled must throw, not return false.
        await expectNotOpenRefusal("isMonitoringEnabled") { _ = try await store.isMonitoringEnabled() }
        await expectNotOpenRefusal("setMonitoringEnabled") { try await store.setMonitoringEnabled(true) }
        await expectNotOpenRefusal("insertMetric") {
            try await store.insertMetric(name: "m", value: 1, tags: [:], ts: 1_700_000_000, dropboxID: "d")
        }
        await expectNotOpenRefusal("insertEvent") {
            try await store.insertEvent(kind: "capture", nounType: 1, rowID: "r", estate: "e",
                                        ts: 1_700_000_000, dropboxID: "d")
        }
        await expectNotOpenRefusal("writeTopologySnapshot") {
            try await store.writeTopologySnapshot(estate: "e", generatedAt: now, payload: Data("{}".utf8))
        }
        await expectNotOpenRefusal("latestTopologySnapshot") { _ = try await store.latestTopologySnapshot(estate: "e") }
        await expectNotOpenRefusal("loadTopologyFingerprint") { _ = try await store.loadTopologyFingerprint(estate: "e") }
        await expectNotOpenRefusal("queryMetrics") { _ = try await store.queryMetrics() }
        await expectNotOpenRefusal("queryMetricsByNames") { _ = try await store.queryMetricsByNames(["m"]) }
        await expectNotOpenRefusal("queryLatestMetricsByNamesAndDropboxes") {
            _ = try await store.queryLatestMetricsByNamesAndDropboxes(["m"], dropboxIDs: ["d"])
        }
        await expectNotOpenRefusal("countMetrics") { _ = try await store.countMetrics() }
        await expectNotOpenRefusal("queryMetricAggregatesByDropbox") {
            _ = try await store.queryMetricAggregatesByDropbox(forDropboxIDs: ["d"])
        }
        await expectNotOpenRefusal("queryEvents") { _ = try await store.queryEvents() }
        await expectNotOpenRefusal("deleteMetricsBefore") { _ = try await store.deleteMetricsBefore(cutoff: now, now: now) }
        await expectNotOpenRefusal("deleteEventsBefore") { _ = try await store.deleteEventsBefore(cutoff: now, now: now) }
        await expectNotOpenRefusal("storageStats") { _ = try await store.storageStats(now: now) }

        try await store.open()
        defer { Task { await store.close() } }
        #expect(try await store.countMetrics() == 0, "the refused insert must have written nothing")
    }

    /// Vector 2: a second instance on a file another instance already opened
    /// is still refused until it calls open() itself.
    @Test func unopenedInstanceOnExistingStoreIsRefused() async throws {
        let url = makeTempURL()
        let storeA = try StatsStore(url: url)
        try await storeA.open()
        defer { Task { await storeA.close() } }
        try await storeA.insertMetric(name: "m", value: 1, tags: [:], ts: 1_700_000_000, dropboxID: "a")

        let storeB = try StatsStore(url: url)
        await expectNotOpenRefusal("B.isMonitoringEnabled") { _ = try await storeB.isMonitoringEnabled() }
        await expectNotOpenRefusal("B.queryMetrics") { _ = try await storeB.queryMetrics() }
        await expectNotOpenRefusal("B.countMetrics") { _ = try await storeB.countMetrics() }
    }

    /// Vector 3: a second open() on an opened store is the same idempotent
    /// open; it keeps a user-set flag and leaves the store usable.
    @Test func doubleOpenIsIdempotent() async throws {
        let store = try StatsStore(url: makeTempURL())
        try await store.open()
        defer { Task { await store.close() } }
        try await store.setMonitoringEnabled(false)

        try await store.open()

        #expect(try await store.isMonitoringEnabled() == false)
        try await store.insertMetric(name: "m", value: 1, tags: [:], ts: 1_700_000_000, dropboxID: "d")
        #expect(try await store.countMetrics() == 1)
    }

    /// Vector 4: after close() the store refuses I/O and refuses to reopen;
    /// a second close() is harmless.
    @Test func closedStoreRefusesIoAndReopen() async throws {
        let store = try StatsStore(url: makeTempURL())
        try await store.open()
        await store.close()

        await expectNotOpenRefusal("isMonitoringEnabled after close") { _ = try await store.isMonitoringEnabled() }
        await expectNotOpenRefusal("insertMetric after close") {
            try await store.insertMetric(name: "m", value: 1, tags: [:], ts: 1_700_000_000, dropboxID: "d")
        }
        do {
            try await store.open()
            Issue.record("open after close: expected the not-open refusal")
        } catch {
            guard case .storage(let inner) = error as? ObserverSinkError else {
                Issue.record("open after close: unexpected error \(error)")
                return
            }
            #expect(inner == .backendUnavailable(reason: StatsStore.notOpenReason))
            #expect(StatsStore.isNotOpenRefusal(error))
        }

        await store.close()
    }

    @Test func closeWaitsForInFlightCalls() async throws {
        let store = try StatsStore(url: makeTempURL())
        try await store.open()
        let latch = FirstCallLatch(count: 8)

        await withTaskGroup(of: Void.self) { group in
            for worker in 0..<8 {
                group.addTask {
                    var first = true
                    while true {
                        do {
                            switch worker % 5 {
                            case 0:
                                try await store.insertMetric(name: "race", value: 1, tags: [:],
                                                             ts: 1_700_000_000, dropboxID: "d")
                            case 1: _ = try await store.queryMetrics()
                            case 2: _ = try await store.isMonitoringEnabled()
                            case 3: _ = try await store.countMetrics()
                            default:
                                try await store.writeTopologySnapshot(
                                    estate: "e", generatedAt: Date(timeIntervalSince1970: 1_700_000_000),
                                    payload: Data("{}".utf8))
                            }
                            if first {
                                first = false
                                await latch.completed()
                            }
                        } catch {
                            #expect(!first, "worker \(worker) failed before its first call completed")
                            #expect(StatsStore.isNotOpenRefusal(error), "worker \(worker): \(error)")
                            if first { await latch.completed() }
                            return
                        }
                    }
                }
            }
            await latch.wait()
            await store.close()
        }
        await expectNotOpenRefusal("countMetrics after concurrent close") { _ = try await store.countMetrics() }
    }

    /// Vector 6: the sink drops refused samples without throwing, counts each,
    /// and logs once per condition; a successful flag read clears the latch.
    @Test func sinkSurfacesNotOpenRefusalOnce() async throws {
        let store = try StatsStore(url: makeTempURL())
        let sink = PersistenceStatsSink(store: store, dropboxID: "sink-lifecycle")
        let sample = StatSample.metric(name: "m", value: 1, tags: [:], ts: 1_700_000_000)

        // Unopened store: three samples, three refusals, one log line.
        for _ in 0..<3 { sink.receive(sample) }
        #expect(try await waitUntil { sink.notOpenRefusalCount == 3 },
                "refusal count is \(sink.notOpenRefusalCount), expected 3")
        #expect(sink.notOpenRefusalLogCount == 1)

        // Opened store: nothing was stored by the refused samples; one new sample is stored.
        try await store.open()
        #expect(try await store.countMetrics() == 0)
        sink.receive(sample)
        #expect(try await waitUntil { try await store.countMetrics() == 1 },
                "the sample after open() was not stored")
        #expect(sink.notOpenRefusalCount == 3)
        #expect(sink.notOpenRefusalLogCount == 1)

        // Closed store: the successful flag read cleared the latch, so the refusal logs again.
        await store.close()
        sink.receive(sample)
        #expect(try await waitUntil { sink.notOpenRefusalLogCount == 2 },
                "refusal log count is \(sink.notOpenRefusalLogCount), expected 2")
        #expect(sink.notOpenRefusalCount == 4)
    }
}
