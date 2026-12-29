// ObserverWindowTests.swift
//
// Force-tests for the resident observer program's window and gate, at the
// AriaResident composition layer:
//   1. observer enabled  → sample recorded in the bounded window
//   2. observer disabled → no crash + explicit off state (not silent)
//   3. bounded window     → overflow evicts oldest, bound holds
// The window-to-store forward is in ObserverForwardTests.swift.
//
// The enable decision (env ARIA_MCP_OBSERVER OR store flag) is pure and is
// tested in the unit target's ObserverTests.swift.
//
// These tests install and enable the process-wide Intellectus global, so a
// sample from any suite running beside them reaches the observer's window:
// they live in the integration group. Cross-suite isolation is provided by
// `intellectusGlobalGate.withLock`, which gates each test body against
// concurrent global state access.

import Testing
import Foundation
import IntellectusLib
import ObserverSink
@testable import AriaResident

// MARK: - Window + gate (modifies the Intellectus global → serialized)

@Suite("Observer — bounded window + gate", .serialized)
struct ObserverWindowTests {

    /// Restore the global Intellectus state after each window test.
    private func restoreGlobal() {
        Intellectus.setEnabled(false)
        Intellectus.install(sink: NoOpSink.shared)
    }

    /// A unique metric name for this test invocation, so the window snapshot
    /// can be filtered to exactly the samples THIS test emitted — robust to a
    /// concurrent observer-emitting test polluting the shared window.
    private func uniqueName(_ tag: String) -> String {
        "obs.\(tag).\(UUID().uuidString)"
    }

    @Test("FORCE: observer enabled → sample recorded in the window")
    func enabledRecordsInWindow() async throws {
        await intellectusGlobalGate.withLock {
            let observer = Observer(forward: nil, windowCapacity: 16)
            observer.install()
            observer.setEnabled(true)
            defer { restoreGlobal() }

            #expect(observer.isEnabled == true)
            let name = uniqueName("on")
            Intellectus.report(.metric(name: name, value: 1.0, tags: [:], ts: 42.0))
            // Filter to this test's unique marker — exactly one, at ts 42.0.
            let mine = observer.window.snapshot().filter { metricName($0) == name }
            #expect(mine.count == 1)
            #expect(mine.first?.ts == 42.0)
        }
    }

    @Test("FORCE: observer disabled → no sample recorded + explicit off state")
    func disabledIsExplicitOffAndDoesNotRecord() async throws {
        await intellectusGlobalGate.withLock {
            let observer = Observer(forward: nil, windowCapacity: 16)
            observer.install()
            observer.setEnabled(false)
            defer { restoreGlobal() }

            // Explicit, observable off — not silent.
            #expect(observer.isEnabled == false)
            // Reporting while off must not crash and must not record THIS sample.
            let name = uniqueName("off")
            Intellectus.report(.metric(name: name, value: 1.0, tags: [:], ts: 0.0))
            let mine = observer.window.snapshot().filter { metricName($0) == name }
            #expect(mine.isEmpty, "disabled observer must not record the emitted sample")
        }
    }

    @Test("FORCE: bounded window overflow evicts oldest, bound holds")
    func boundedWindowHolds() async throws {
        await intellectusGlobalGate.withLock {
            let observer = Observer(forward: nil, windowCapacity: 3)
            observer.install()
            observer.setEnabled(true)
            defer { restoreGlobal() }

            let name = uniqueName("flood")
            for i in 0..<10 {
                Intellectus.report(.metric(name: name, value: Double(i), tags: [:], ts: Double(i)))
            }
            // Bound holds regardless of volume: capacity is 3. Even if a stray
            // concurrent sample lands, the bound is an upper limit.
            #expect(observer.window.count <= 3)
            // Of THIS test's samples, at most 3 survive eviction and they are
            // the 3 most recent (ts 7, 8, 9). Filtering by the unique name makes
            // this immune to any other sample sharing the window.
            let mineTs = observer.window.snapshot()
                .filter { metricName($0) == name }
                .map(\.ts)
                .sorted()
            #expect(mineTs == [7.0, 8.0, 9.0],
                    "only the 3 newest of this test's samples are retained")
        }
    }

    @Test("toggling off after on stops recording (explicit off mid-flight)")
    func toggleOffStopsRecording() async throws {
        await intellectusGlobalGate.withLock {
            let observer = Observer(forward: nil, windowCapacity: 16)
            observer.install()
            observer.setEnabled(true)
            defer { restoreGlobal() }

            let before = uniqueName("before")
            let after = uniqueName("after")
            Intellectus.report(.metric(name: before, value: 1.0, tags: [:], ts: 1.0))
            #expect(observer.window.snapshot().contains { metricName($0) == before })

            observer.setEnabled(false)
            #expect(observer.isEnabled == false)
            Intellectus.report(.metric(name: after, value: 2.0, tags: [:], ts: 2.0))
            // The post-disable sample must not be recorded; the pre-disable one
            // still is. Both checks filter on this test's unique markers.
            #expect(!observer.window.snapshot().contains { metricName($0) == after },
                    "no sample recorded after disable")
            #expect(observer.window.snapshot().contains { metricName($0) == before },
                    "pre-disable sample still present")
        }
    }
}
