// MLBench/measureLatticeDistance.swift
//
// Times UDCTreeDistance.distance.

import Foundation
import BenchPaths
import Harness
import SubstrateTypes
import SubstrateML
import GeniusLocusKit

func measureLatticeDistance(_ rng: inout SplitMix64SW, _ wu: UInt64, _ me: UInt64) -> [Measurement] {
    var out: [Measurement] = []
    let pairs: [(String, String)] = [
        ("003", "004"),
        ("003.13", "003.14"),
        ("003.13.5.2", "003.13.5.7"),
        ("003.13.5.2.1.4.7.9", "003.13.5.2.1.4.7.8"),
    ]
    for (a, b) in pairs {
        let t = timeLoop(warmupNs: wu, measureNs: me) { blackHole(UDCTreeDistance.distance(a, b)) }
        out.append(make("lattice_distance_udc", "len=\(a.count)", t))
    }
    return out
}
