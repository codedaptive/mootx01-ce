// FloatTableScanTests+ScoringSeam.swift
//
// The scoring seam allocates nothing per row (Darwin only). The suite: FloatTableScanTests.swift.

import Testing
import EngramLib
import PersistenceKit
import PersistenceKitSQLite
import Foundation
@testable import SynapseKit

// MARK: - The scoring seam allocates nothing per row

#if canImport(Darwin)

extension FloatTableScanTests {
    /// The seam is everything the scan does to a row once the storage layer
    /// has handed it over: read the three columns, score the payload bytes,
    /// offer the key to the bounded top-k. The rows below are built before
    /// the measurement, as the storage layer builds them before the scan sees
    /// them. The measurement counts the calling thread only, and the loop
    /// never suspends, so no other thread's work can reach the count.
    @Test func floatTableScanScoringSeamAllocatesNothingPerRow() {
        let rowCount = 2_000
        let dim = 64
        let k = 10
        var rng = HNSWBuildRNG(state: 0x5EA7)
        let probe = Self.vector(&rng, dim)
        // Item ids longer than a Swift small string (15 bytes), so each is a
        // heap buffer the top-k must retain rather than copy.
        let rows: [StorageRow] = (0..<rowCount).map { i in
            let payload = VectorPayload(floats: Self.vector(&rng, dim))
            return StorageRow(values: [
                "item_id": .text(String(format: "scan-seam-item-%07d", i)),
                "vector_index": .int(0),
                "payload": .blob(Data(payload.bytes)),
            ])
        }

        for metric in [FloatMetric.cosine, .l2, .dot] {
            for nearest in [true, false] {
                var top = FloatScanTopK(k: k, nearest: nearest)
                probe.withUnsafeBufferPointer { lanes in
                    // The first k offers fill the list: not measured.
                    for i in 0..<k {
                        offerFloatScanRow(&top, row: rows[i], probe: lanes, metric: metric,
                                          acceptingItemID: nil)
                    }
                    // A `while` loop: a `for in` over a Range allocates once per
                    // iteration in this Debug build and would count against the
                    // seam.
                    let ((), reading) = AllocProbe.measure(thisThreadOnly: true) {
                        var i = k
                        while i < rowCount {
                            offerFloatScanRow(&top, row: rows[i], probe: lanes, metric: metric,
                                              acceptingItemID: nil)
                            i += 1
                        }
                    }
                    #expect(top.count == k)
                    #expect(reading.allocations == 0,
                            "\(metric) nearest=\(nearest): scoring \(rowCount - k) rows made \(reading.allocations) allocations")
                }
            }
        }
    }

    /// The seam test above passes only if the probe would catch a per-row
    /// decode. This runs one under the same measurement: a `[Float]` decoded
    /// from every payload.
    @Test func floatTableScanSeamProbeSeesAPerRowDecode() {
        let rowCount = 2_000
        let dim = 64
        var rng = HNSWBuildRNG(state: 0x5EA8)
        let payloads: [Data] = (0..<rowCount).map { _ in
            Data(VectorPayload(floats: Self.vector(&rng, dim)).bytes)
        }
        let ((), reading) = AllocProbe.measure(thisThreadOnly: true) {
            var sink: Float = 0
            for data in payloads {
                let decoded: [Float] = data.withUnsafeBytes { bytes in
                    (0..<dim).map { i in
                        Float(bitPattern: UInt32(littleEndian:
                            bytes.loadUnaligned(fromByteOffset: i * 4, as: UInt32.self)))
                    }
                }
                sink += decoded[0]
            }
            _ = sink
        }
        #expect(reading.allocations >= rowCount,
                "\(reading.allocations) allocations for \(rowCount) decoded rows")
    }
}
#endif
