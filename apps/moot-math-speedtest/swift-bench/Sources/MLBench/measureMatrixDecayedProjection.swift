// MLBench/measureMatrixDecayedProjection.swift
//
// Times the GLK decayed matrix projection passes.

import Foundation
import BenchPaths
import Harness
import SubstrateTypes
import SubstrateML
import GeniusLocusKit

func measureMatrixDecayedProjection(_ rng: inout SplitMix64SW, _ wu: UInt64, _ me: UInt64) -> [Measurement] {
    // Decayed matrix projections: the per-entry exp(−age·ln2/τ) FULL-recompute
    // pass that runs in every matrix-tier maintenance cycle. O(audit log) by
    // design (fp non-associativity forbids incremental decay). Graded log sizes
    // characterize the maintenance cost as estates grow. Synthetic log: one
    // capture bundle every 15 minutes, 4 bitmap-field entries per bundle, ages
    // spread so decay weights vary; nowMs is one day past the last bundle. The
    // 15-minute spacing keeps a CONSTANT ~17 bundles inside the 256-minute
    // temporal-causality fold window, so cells scale linearly with log size
    // (the production question). Denser spacing would multiply window pairing
    // rather than log-size scaling.
    var out: [Measurement] = []
    for nEntries in [1_000, 10_000, 100_000] {
        let bundles = nEntries / 4
        var entries: [UnifiedAuditEntry] = []
        entries.reserveCapacity(nEntries)
        let baseMs: Int64 = 1_700_000_000_000
        let fields = ["bitmap.adjective", "bitmap.operational", "bitmap.temporal", "bitmap.provenance"]
        for b in 0..<bundles {
            let w0 = rng.next(), w1 = rng.next()
            var bytes = [UInt8](repeating: 0, count: 16)
            for j in 0..<8 {
                bytes[j] = UInt8((w0 >> (UInt64(j) * 8)) & 0xFF)
                bytes[8 + j] = UInt8((w1 >> (UInt64(j) * 8)) & 0xFF)
            }
            let row = UUID(uuid: (bytes[0], bytes[1], bytes[2], bytes[3],
                                  bytes[4], bytes[5], bytes[6], bytes[7],
                                  bytes[8], bytes[9], bytes[10], bytes[11],
                                  bytes[12], bytes[13], bytes[14], bytes[15]))
            let at = HLC(physicalTime: baseMs + Int64(b) * 900_000, logicalCount: 0, nodeID: 1)
            for field in fields {
                // |1 keeps every bitmap non-zero so each entry yields a coordinate.
                entries.append(UnifiedAuditEntry(
                    tier: .locus, hlc: at, verb: .capture, rowID: row,
                    fieldPath: field, beforeValue: .null,
                    afterValue: .bitmap(rng.next() | 1)))
            }
        }
        let log = UnifiedAuditLog(entries: entries)
        let nowMs = baseMs + Int64(bundles) * 900_000 + 86_400_000
        var t = timeLoop(warmupNs: wu, measureNs: me) {
            blackHole(MatrixTier.decayedCoOccurrence(from: log, nowMs: nowMs))
        }
        out.append(make("matrix_decayed_co_occurrence", "entries=\(nEntries)", t))
        t = timeLoop(warmupNs: wu, measureNs: me) {
            blackHole(MatrixTier.rebuildTemporal(from: log, decayNowMs: nowMs))
        }
        out.append(make("matrix_rebuild_temporal_decayed", "entries=\(nEntries)", t))
    }
    return out
}
