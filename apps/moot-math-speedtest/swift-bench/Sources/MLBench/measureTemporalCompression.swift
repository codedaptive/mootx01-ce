// MLBench/measureTemporalCompression.swift
//
// Times TemporalCompression.compress.

import Foundation
import BenchPaths
import Harness
import SubstrateTypes
import SubstrateML
import GeniusLocusKit

func measureTemporalCompression(_ rng: inout SplitMix64SW, _ wu: UInt64, _ me: UInt64) -> [Measurement] {
    var out: [Measurement] = []
    for nRows in [100, 1_000, 10_000] {
        var rows: [Fingerprint256] = []
        for _ in 0..<nRows {
            rows.append(Fingerprint256(block0: rng.next(), block1: rng.next(), block2: rng.next(), block3: rng.next()))
        }
        let start = HLC(physicalTime: 1_700_000_000_000, logicalCount: 0, nodeID: 1)
        let end = HLC(physicalTime: 1_700_000_000_000 + 3600, logicalCount: 0, nodeID: 1)
        let t = timeLoop(warmupNs: wu, measureNs: me) { blackHole(TemporalCompression.compress(rows: rows, startHLC: start, endHLC: end, level: .hour)) }
        out.append(make("temporal_compression_compress", "rows=\(nRows)", t))
    }
    return out
}
