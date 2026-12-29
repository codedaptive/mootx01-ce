// TopKBench/jaccardTopK.swift
//
// The brute-force Jaccard top-K scan the jaccard metric times.

import Foundation
import BenchPaths
import Harness
import GeniusLocusReference
import SubstrateTypes

/// Brute-force Jaccard top-K over SubstrateTypes fingerprints — the
/// production scan shape (SynapseKit serves BinaryMetric.jaccard from
/// the brute-force engine; per-pair math is SubstrateTypes.Jaccard).
/// Descending insertion ladder, same workload shape as the kernels'
/// hammingTopK; scalar only.
func jaccardTopK(probe: SubstrateTypes.Fingerprint256,
                 candidates: [SubstrateTypes.Fingerprint256],
                 k: Int) -> [(index: Int, similarity: Double)]
{
    guard k > 0 else { return [] }
    var best: [(index: Int, similarity: Double)] = []
    best.reserveCapacity(k)
    for (i, c) in candidates.enumerated() {
        let s = Jaccard.similarity(probe, c)
        if best.count < k {
            var j = best.count
            best.append((i, s))
            while j > 0 && best[j - 1].similarity < s {
                best[j] = best[j - 1]
                j -= 1
            }
            best[j] = (i, s)
        } else if s > best[k - 1].similarity {
            var j = k - 1
            while j > 0 && best[j - 1].similarity < s {
                best[j] = best[j - 1]
                j -= 1
            }
            best[j] = (i, s)
        }
    }
    return best
}
