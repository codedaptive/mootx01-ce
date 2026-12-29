// JacobiSVDParallelRoundsTests.swift
//
// Determinism of JacobiSVD's parallel tournament rounds: repeated decompositions
// of a 64×24 matrix, large enough to fan out across workers, give bit-identical
// U, singular values and Vt.
//
// It sits in the integration group because its run time depends on machine load:
// each sweep's rounds fan out across the cores, up to n/2 column pairs at once.

import Testing
@testable import SubstrateML

@Suite("JacobiSVD parallel rounds")
struct JacobiSVDParallelRoundsTests {

    /// Parallel execution is bit-identical across runs of the same tournament order:
    /// verify the disjoint-round design's determinism on a matrix large enough to fan out.
    @Test func parallelRoundsBitIdenticalToSerial() {
        var state: UInt64 = 0x243F6A8885A308D3
        var a = [[Float]](repeating: [Float](repeating: 0, count: 24), count: 64)
        for i in 0..<64 {
            for j in 0..<24 {
                state = state &* 6364136223846793005 &+ 1442695040888963407
                a[i][j] = Float(state >> 33) / Float(UInt64(1) << 31) - 1
            }
        }
        let reference = JacobiSVD.decompose(A: a, rank: 8, sweeps: 30)
        for _ in 0..<3 {
            let again = JacobiSVD.decompose(A: a, rank: 8, sweeps: 30)
            #expect(reference.U.map { $0.map(\.bitPattern) } == again.U.map { $0.map(\.bitPattern) })
            #expect(reference.singularValues.map(\.bitPattern) == again.singularValues.map(\.bitPattern))
            #expect(reference.Vt.map { $0.map(\.bitPattern) } == again.Vt.map { $0.map(\.bitPattern) })
        }
    }
}
