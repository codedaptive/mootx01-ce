// FloatTableScanTests+AllocationProbe.swift
//
// The allocation probe counts what it is asked about (Darwin only). The suite: FloatTableScanTests.swift.

import Testing
import EngramLib
import PersistenceKit
import PersistenceKitSQLite
import Foundation
@testable import SynapseKit

#if canImport(Darwin)

extension FloatTableScanTests {
    /// Runs per measurement. Other threads of the test process add to an
    /// all-thread count and never subtract, so the lowest of several runs is
    /// the one the scan itself explains.
    static let measuredRuns = 5

    /// The probe has to see allocations at all, or every bound in
    /// FloatTableScanTests+AllocationShape.swift would pass on a probe that
    /// counts nothing.
    @Test func allocationProbeCountsTheBlocksItIsAskedAbout() {
        #expect(AllocProbe.isAvailable, "malloc_logger is not exported on this system")
        let (blocks, reading) = AllocProbe.measure(thisThreadOnly: true) { () -> [[UInt8]] in
            (0..<1000).map { i in [UInt8](repeating: UInt8(truncatingIfNeeded: i), count: 256) }
        }
        #expect(blocks.count == 1000)
        #expect(reading.allocations >= 1000, "\(reading.allocations) allocations for 1000 arrays")
        #expect(reading.peakLiveBytes >= 1000 * 256,
                "\(reading.peakLiveBytes) live bytes for 1000 arrays of 256 bytes")
    }

    /// A this-thread measurement must not count another thread's work.
    @Test func allocationProbeCountsOnlyTheCallingThreadWhenAskedTo() {
        let done = DispatchSemaphore(value: 0)
        let (_, reading) = AllocProbe.measure(thisThreadOnly: true) { () -> Void in
            Thread.detachNewThread {
                var keep: [[UInt8]] = []
                for i in 0..<5000 { keep.append([UInt8](repeating: UInt8(truncatingIfNeeded: i), count: 64)) }
                _ = keep.count
                done.signal()
            }
            done.wait()
        }
        #expect(reading.allocations < 500,
                "\(reading.allocations) allocations counted for work done on another thread")
    }

    /// An async measurement counts the awaiting task's work wherever it runs
    /// (an `await` onto another executor keeps the task) and no other task's.
    /// Without that, the whole-scan bounds (+AllocationShape) would count whatever the other
    /// suites of the test process happen to be doing.
    @Test func allocationProbeFollowsTheMeasuringTaskAndOnlyIt() async {
        let (_, reading) = await AllocProbe.measureAsync { () async -> Void in
            // Another task's allocations, awaited from inside the measurement.
            await Task.detached {
                var keep: [[UInt8]] = []
                for i in 0..<5000 { keep.append([UInt8](repeating: UInt8(truncatingIfNeeded: i), count: 64)) }
                _ = keep.count
            }.value
            // This task's own allocations, made after a hop to the global executor.
            let own = await Self.allocateOffTheCallersExecutor(arrays: 1000)
            #expect(own == 1000)
        }
        #expect(reading.allocations >= 1000,
                "\(reading.allocations) allocations counted for 1000 arrays the measured task made")
        #expect(reading.allocations < 1000 + 500,
                "\(reading.allocations) allocations counted: another task's 5000 arrays reached the count")
    }

    /// A nonisolated async function: it runs on the global executor, not on the
    /// caller's, within the caller's task.
    @concurrent private static func allocateOffTheCallersExecutor(arrays: Int) async -> Int {
        var keep: [[UInt8]] = []
        var i = 0
        while i < arrays {
            keep.append([UInt8](repeating: UInt8(truncatingIfNeeded: i), count: 64))
            i += 1
        }
        return keep.count
    }
}
#endif
