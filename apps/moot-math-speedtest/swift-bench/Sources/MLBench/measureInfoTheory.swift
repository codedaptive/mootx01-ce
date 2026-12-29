// MLBench/measureInfoTheory.swift
//
// Times the InformationTheory measures.

import Foundation
import BenchPaths
import Harness
import SubstrateTypes
import SubstrateML
import GeniusLocusKit

func measureInfoTheory(_ rng: inout SplitMix64SW, _ wu: UInt64, _ me: UInt64) -> [Measurement] {
    var out: [Measurement] = []
    for k in [64, 256, 1024] {
        func makeDist() -> [Float32] {
            var raw: [Float32] = []
            for _ in 0..<k { raw.append(rng.nextF32()) }
            let s = raw.reduce(Float32(0), +)
            return raw.map { $0 / s }
        }
        let p = makeDist()
        let q = makeDist()
        var t = timeLoop(warmupNs: wu, measureNs: me) { blackHole(InformationTheory.entropy(p)) }
        out.append(make("info_theory_entropy", "k=\(k)", t))
        t = timeLoop(warmupNs: wu, measureNs: me) { blackHole(InformationTheory.klDivergence(p, q)) }
        out.append(make("info_theory_kl", "k=\(k)", t))
        t = timeLoop(warmupNs: wu, measureNs: me) { blackHole(InformationTheory.crossEntropy(p, q)) }
        out.append(make("info_theory_cross_entropy", "k=\(k)", t))
        let side = Int(Double(k).squareRoot())
        var joint: [[Float32]] = []
        for _ in 0..<side {
            var row: [Float32] = []
            for _ in 0..<side { row.append(rng.nextF32()) }
            joint.append(row)
        }
        let total = joint.flatMap{$0}.reduce(Float32(0), +)
        joint = joint.map { $0.map { $0 / total } }
        t = timeLoop(warmupNs: wu, measureNs: me) { blackHole(InformationTheory.mutualInformation(joint: joint)) }
        out.append(make("info_theory_mi", "k=\(k)", t))
    }
    return out
}
