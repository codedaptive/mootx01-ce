// MLBench/measureBradleyTerry.swift
//
// Times BradleyTerryEstimator observe and observeBatch.

import Foundation
import BenchPaths
import Harness
import SubstrateTypes
import SubstrateML
import GeniusLocusKit

func measureBradleyTerry(_ rng: inout SplitMix64SW, _ wu: UInt64, _ me: UInt64) -> [Measurement] {
    var out: [Measurement] = []
    for nItems in [10, 100, 1_000] {
        var ids: [UUID] = []
        for _ in 0..<nItems {
            var bytes: [UInt8] = []
            for _ in 0..<2 {
                let v = rng.next()
                withUnsafeBytes(of: v) { bytes.append(contentsOf: $0) }
            }
            let uuid = UUID(uuid: (bytes[0],bytes[1],bytes[2],bytes[3],bytes[4],bytes[5],bytes[6],bytes[7],
                                   bytes[8],bytes[9],bytes[10],bytes[11],bytes[12],bytes[13],bytes[14],bytes[15]))
            ids.append(uuid)
        }
        let batchSize = min(nItems, 50)
        var obs: [PreferenceObservation] = []
        for i in 0..<batchSize {
            obs.append(PreferenceObservation(winnerID: ids[i % nItems],
                                              losers: [ids[(i + 1) % nItems], ids[(i + 2) % nItems]]))
        }
        var est = BradleyTerryEstimator(learningRate: 0.1, l2: 0.001)
        let single = obs[0]
        let t1 = timeLoop(warmupNs: wu, measureNs: me) { est.observe(single) }
        out.append(make("bradley_terry_observe", "items=\(nItems)", t1))
        var est2 = BradleyTerryEstimator(learningRate: 0.1, l2: 0.001)
        let t2 = timeLoop(warmupNs: wu, measureNs: me) { est2.observeBatch(obs) }
        out.append(make("bradley_terry_observe_batch", "items=\(nItems),batch=\(obs.count)", t2))
    }
    return out
}
