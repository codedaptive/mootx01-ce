// MLBench/measureMomentSummary.swift
//
// Times MomentSummary.summarize.

import Foundation
import BenchPaths
import Harness
import SubstrateTypes
import SubstrateML
import GeniusLocusKit

func measureMomentSummary(_ rng: inout SplitMix64SW, _ wu: UInt64, _ me: UInt64) -> [Measurement] {
    var out: [Measurement] = []
    for nRows in [100, 1_000, 10_000, 100_000] {
        // Build [RowLite]: the lightweight path the dreaming daemon uses.
        // The full [Row] overload exists for production callsites and is not measured here.
        var rows: [RowLite] = []
        rows.reserveCapacity(nRows)
        for i in 0..<nRows {
            let fp = Fingerprint256(block0: rng.next(), block1: rng.next(), block2: rng.next(), block3: rng.next())
            let hlc = HLC(physicalTime: 1_700_000_000_000 + Int64(i), logicalCount: 0, nodeID: 1)
            rows.append(RowLite(fingerprint: fp, captureHLC: hlc))
        }
        let window = TimeRange(start: HLC(physicalTime: 1_700_000_000_000, logicalCount: 0, nodeID: 1),
                                end:   HLC(physicalTime: 1_700_000_000_000 + Int64(nRows), logicalCount: 0, nodeID: 1))
        let t = timeLoop(warmupNs: wu, measureNs: me) {
            blackHole(MomentSummary.summarize(rows: rows, window: window, activeDuring: MomentSummary.capturedDuring))
        }
        out.append(make("moment_summary", "rows=\(nRows)", t))
    }
    return out
}
