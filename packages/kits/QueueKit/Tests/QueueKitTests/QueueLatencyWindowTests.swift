// QueueLatencyWindowTests.swift
//
// QueueLatencyWindow percentiles (QueueLatencyWindow.swift), in the supporting-type suite.

import Testing
import Foundation
@testable import QueueKit

extension SupportingTypeTests {

    // MARK: - QueueLatencyWindow

    @Test func latencyWindowEmptyReturnsZero() {
        let w = QueueLatencyWindow()
        #expect(w.percentile(50) == 0.0)
        #expect(w.percentile(95) == 0.0)
    }

    @Test func latencyWindowSingleSampleAllPercentiles() {
        var w = QueueLatencyWindow()
        w.append(42.0)
        #expect(w.percentile(0) == 42.0)
        #expect(w.percentile(50) == 42.0)
        #expect(w.percentile(100) == 42.0)
    }

    @Test func latencyWindowP50P95KnownSet() {
        // 10 samples [1..10]; sorted: [1,2,3,4,5,6,7,8,9,10]
        // p50: idx = Int(0.5 * 9) = 4 → sorted[4] = 5.0
        // p95: idx = Int(0.95 * 9) = Int(8.55) = 8 → sorted[8] = 9.0
        var w = QueueLatencyWindow()
        for i in 1...10 { w.append(Double(i)) }
        #expect(w.percentile(50) == 5.0,
                "p50 of [1..10] must be 5.0; got \(w.percentile(50))")
        #expect(w.percentile(95) == 9.0,
                "p95 of [1..10] must be 9.0; got \(w.percentile(95))")
    }

    @Test func latencyWindowRollsOffOldestSamples() {
        // capacity=3: after 4 appends window = [2, 3, 100] (1.0 evicted)
        // sorted = [2, 3, 100]; p50: idx = Int(0.5 * 2) = 1 → sorted[1] = 3.0
        var w = QueueLatencyWindow(capacity: 3)
        w.append(1.0)
        w.append(2.0)
        w.append(3.0)
        w.append(100.0)   // evicts 1.0
        #expect(w.percentile(50) == 3.0,
                "p50 of capacity-evicted window [2,3,100] must be 3.0; got \(w.percentile(50))")
    }

    // NaN / infinity / out-of-range p must return 0 without trapping.
    @Test func latencyWindowNaNAndInfinityReturnZero() {
        var w = QueueLatencyWindow()
        w.append(10.0)
        w.append(20.0)
        // Non-finite inputs must return 0, not trap.
        #expect(w.percentile(.nan) == 0.0, "percentile(NaN) must return 0")
        #expect(w.percentile(.infinity) == 0.0, "percentile(+inf) must return 0")
        #expect(w.percentile(-.infinity) == 0.0, "percentile(-inf) must return 0")
        // Out-of-range inputs must return 0.
        #expect(w.percentile(-1.0) == 0.0, "percentile(-1) must return 0")
        #expect(w.percentile(101.0) == 0.0, "percentile(101) must return 0")
        // Boundary values must still work.
        #expect(w.percentile(0.0) == 10.0, "percentile(0) must return the minimum sample")
        #expect(w.percentile(100.0) == 20.0, "percentile(100) must return the maximum sample")
    }
}
