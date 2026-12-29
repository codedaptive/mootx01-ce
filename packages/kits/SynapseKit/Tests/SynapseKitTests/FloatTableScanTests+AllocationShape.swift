// FloatTableScanTests+AllocationShape.swift
//
// The float table scan's peak memory and per-row allocations (Darwin only). The suite: FloatTableScanTests.swift.

import Testing
import EngramLib
import PersistenceKit
import PersistenceKitSQLite
import Foundation
@testable import SynapseKit

#if canImport(Darwin)

extension FloatTableScanTests {
    // slow: the peak-memory bound compares against half the 600 x 1024-float payload; ~1.1 s alone (serial runs, 2026-11-05, debug build).
    @Test func floatTableScanPeakMemoryIsAPageNotTheTable() async throws {
        let (store, probe) = try await shapeFixture(rows: Self.shapeRows)
        let tablePayloadBytes = Self.shapeRows * Self.shapeDim * 4
        // Warm the serving-generation cache and the storage layer's statement
        // cache, which belong to the store and not to a scan.
        _ = try await store.findNearestFloat(
            probe: probe, modelID: Self.scanModel, limit: 10, metric: .cosine)

        var hitCount = 0
        let measured = try await AllocProbe.minimumReadingAsync(runs: Self.measuredRuns) {
            hitCount = try await store.findNearestFloat(
                probe: probe, modelID: Self.scanModel, limit: 10, metric: .cosine).count
        }
        #expect(hitCount == 10)
        print("float table scan: \(Self.shapeRows) rows, peak \(measured.peakLiveBytes) live bytes, \(measured.allocations) allocations")
        #expect(measured.peakLiveBytes < tablePayloadBytes / 2,
                "the scan held \(measured.peakLiveBytes) bytes live at its peak; the table's payload is \(tablePayloadBytes) bytes, so the scan materialised the table instead of reading it a page at a time")
    }

    @Test func floatTableScanAllocationsPerRowStayBounded() async throws {
        let rowCount = 200
        let (store, probe) = try await shapeFixture(rows: rowCount)
        _ = try await store.findNearestFloat(
            probe: probe, modelID: Self.scanModel, limit: 10, metric: .cosine)

        var hitCount = 0
        let measured = try await AllocProbe.minimumReadingAsync(runs: Self.measuredRuns) {
            hitCount = try await store.findNearestFloat(
                probe: probe, modelID: Self.scanModel, limit: 10, metric: .cosine).count
        }
        #expect(hitCount == 10)
        // The scan itself allocates nothing per candidate (the scoring seam
        // test proves that exactly). What remains per row is the storage
        // layer's row bookkeeping: a column map, the item id text, the payload
        // blob, and the page arrays. The count is the measuring task's own, so
        // it does not move with what other suites do. In this Debug test
        // build the paged scan makes about 39 a row. Decoding each row to a
        // `[Float]` and a key costs about 10,400 a row here (a Range
        // iteration step allocates in Debug, so a per-lane decode is
        // expensive). The bound leaves room for the storage layer's share and
        // a small drift, and none for a per-candidate copy.
        // The peak-memory test above is the build-independent half of the gate.
        let bound = rowCount * Self.allocationsPerRowBound
        #expect(measured.allocations <= bound,
                "\(measured.allocations) allocations for \(rowCount) rows (\(Double(measured.allocations) / Double(rowCount)) a row); the bound is \(Self.allocationsPerRowBound) a row")
    }

    /// Allocations a row may cost the table scan.
    private static let allocationsPerRowBound = 80
}
#endif
