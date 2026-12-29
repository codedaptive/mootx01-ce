// _IntellectusHolderTests.swift
//
// Tests that drive a local `_IntellectusHolder()` and touch no global state:
//   §2 Gating: enabled → sink receives exact sample
//   §3 Fresh holder: starts disabled and skips evaluation
//   §4 Install/enable are thread-safe (concurrent stress)
//   §7 Performance gate: off-path (disabled) overhead is minimal

import Foundation
import Testing
@testable import IntellectusLib

// MARK: - §2 Gating: enabled → sink receives exact sample

@Suite("§2 Gating — enabled path")
struct EnabledGatingTests {

    @Test("sink receives exact metric when enabled")
    func sinkReceivesExactMetricWhenEnabled() {
        let holder = _IntellectusHolder()
        let sink = CountingSink()
        holder.install(sink: sink)
        holder.setEnabled(true)

        holder.report(StatSample.metric(
            name: "locus.capture.latency_ms",
            value: 42.5,
            tags: ["kit": "LocusKit"],
            ts: 1_000_000.0
        ))

        #expect(sink.count == 1)
        if case let .metric(name, value, tags, ts) = sink.all.first {
            #expect(name == "locus.capture.latency_ms")
            #expect(value == 42.5)
            #expect(tags["kit"] == "LocusKit")
            #expect(ts == 1_000_000.0)
        } else {
            Issue.record("expected a .metric sample")
        }
    }

    @Test("sink receives exact event when enabled")
    func sinkReceivesExactEventWhenEnabled() {
        let holder = _IntellectusHolder()
        let sink = CountingSink()
        holder.install(sink: sink)
        holder.setEnabled(true)

        holder.report(StatSample.event(
            kind: .capture,
            nounType: 7,
            rowID: "ABCD-1234",
            estate: "test-estate",
            ts: 2_000_000.0
        ))

        #expect(sink.count == 1)
        if case let .event(kind, nounType, rowID, estate, ts) = sink.all.first {
            #expect(kind == .capture)
            #expect(nounType == 7)
            #expect(rowID == "ABCD-1234")
            #expect(estate == "test-estate")
            #expect(ts == 2_000_000.0)
        } else {
            Issue.record("expected an .event sample")
        }
    }

    @Test("closure IS evaluated when enabled")
    func closureIsEvaluatedWhenEnabled() {
        let holder = _IntellectusHolder()
        let sink = CountingSink()
        holder.install(sink: sink)
        holder.setEnabled(true)

        var closureCallCount = 0
        holder.report({
            closureCallCount += 1
            return StatSample.metric(
                name: "test.closure.eval",
                value: 1.0,
                tags: [:],
                ts: 0.0
            )
        }())

        #expect(closureCallCount == 1,
            "argument expression MUST be evaluated exactly once when enabled")
        #expect(sink.count == 1)
    }

    @Test("toggle disabled after enabled stops emission")
    func toggleDisabledAfterEnabledStopsEmission() {
        let holder = _IntellectusHolder()
        let sink = CountingSink()
        holder.install(sink: sink)
        holder.setEnabled(true)

        holder.report(StatSample.metric(
            name: "before.disable", value: 1.0, tags: [:], ts: 0.0))
        #expect(sink.count == 1)

        holder.setEnabled(false)
        var closureHits = 0
        holder.report({
            closureHits += 1
            return StatSample.metric(
                name: "after.disable", value: 2.0, tags: [:], ts: 0.0)
        }())

        #expect(closureHits == 0, "closure must not run after disable")
        #expect(sink.count == 1, "sink count must not increment after disable")
    }
}

// MARK: - §3 Fresh holder starts disabled and skips evaluation

@Suite("§3 NoOpSink")
struct NoOpSinkTests {

    @Test("A fresh holder is disabled and skips evaluating the report")
    func freshHolderIsDisabledAndSkipsEvaluation() {
        // The holder starts disabled, and a report on it does not evaluate its
        // argument. The installed sink is private and not observable from a
        // test, so the assertions cover only these two observable facts.
        let holder = _IntellectusHolder()
        #expect(holder.isEnabled == false)

        var evaluations = 0
        holder.report({
            evaluations += 1
            return StatSample.metric(
                name: "default.noop", value: 1.0, tags: [:], ts: 0.0)
        }())
        #expect(evaluations == 0, "report on a fresh holder must not evaluate its argument")
    }
}

// MARK: - §4 Thread-safety stress test

@Suite("§4 Thread safety")
struct ThreadSafetyTests {

    @Test("concurrent install and setEnabled do not crash or race")
    func concurrentInstallAndSetEnabled() async {
        let holder = _IntellectusHolder()
        let sink = CountingSink()

        // Spin up 16 concurrent tasks — alternating install/enable/report.
        await withTaskGroup(of: Void.self) { group in
            for i in 0..<16 {
                group.addTask {
                    for _ in 0..<100 {
                        if i % 2 == 0 {
                            holder.install(sink: sink)
                        } else {
                            holder.setEnabled(i % 4 == 1)
                        }
                        holder.report(StatSample.metric(
                            name: "stress.metric",
                            value: Double(i),
                            tags: [:],
                            ts: 0.0
                        ))
                    }
                }
            }
        }
        // The test's main claim is "did not crash or deadlock". The count is
        // nondeterministic: a racing setEnabled(false) may drop reports. Each
        // report delivers at most one sample, so the count cannot exceed
        // 16 tasks x 100 reports = 1600.
        #expect(sink.count <= 1600)
    }
}

// MARK: - §7 Performance smoke (off-path is fast)

@Suite("§7 Performance gate — off-path cost")
struct PerformanceGateTests {

    @Test("10 000 disabled reports complete in under 10 ms")
    func disabledReportThroughput() {
        let holder = _IntellectusHolder()
        // Monitoring disabled — the default.

        let start = Date().timeIntervalSince1970
        for i in 0..<10_000 {
            holder.report(StatSample.metric(
                name: "perf.gate",
                value: Double(i),
                tags: [:],
                ts: 0.0
            ))
        }
        let elapsed = Date().timeIntervalSince1970 - start

        // 10 ms is a generous budget for 10 000 disabled reports.
        // Each should be sub-microsecond; this gate catches gross regressions.
        #expect(elapsed < 0.010,
            "10 000 disabled reports took \(elapsed * 1000) ms — expected < 10 ms")
    }
}
