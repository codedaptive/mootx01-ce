// MetalKernelConcurrencyTests.swift
//
// Concurrency test for MetalKernel on one shared instance.
//
// MetalKernel's pooled path (N <= maxN) writes the anchor, candidate, and count
// buffers, dispatches, and reads the distance buffer back, all on five MTLBuffers
// owned by the instance's MetalBufferPool. MetalBufferPool.lock is held for that
// whole sequence (see dispatchWithPool), so concurrent calls on one instance run
// one at a time. Without the lock, two calls overwrite each other's inputs and
// read each other's distances.
//
// The test checks the observable contract: every concurrent result equals
// ScalarKernel's result for the same inputs. A serial control runs the same inputs
// one call at a time, so a failure in the concurrent test can be told apart from a
// wrong kernel result.
//
// Each child task has its own probe and candidate set, derived from SplitMix64 with
// a seed built from (round, task). No Date and no unseeded randomness, so a failure
// reproduces exactly. Several rounds run so the race has more chances to show.
//
// The test is gated on a constructible default Metal device. On a host without one,
// the test is reported as skipped, not passed.

import Testing
@testable import SubstrateKernel
import SubstrateTypes

// MARK: - Gate

/// True when `MetalKernel()` constructs on this host (a default GPU exists and the
/// shader compiles). Uses the pooled default `maxN`, the same path the concurrency
/// test exercises.
private let metalDeviceAvailable: Bool = MetalKernel() != nil

// MARK: - Deterministic fixtures

/// SplitMix64 generator. The constants match the other SubstrateKernel fixtures.
/// It is seeded explicitly so every (round, task) pair gets its own fixed input.
private struct ConcurrencySplitMix64 {
    var state: UInt64

    mutating func next() -> UInt64 {
        state &+= 0x9E37_79B9_7F4A_7C15
        var z = state
        z = (z ^ (z >> 30)) &* 0xBF58_476D_1CE4_E5B9
        z = (z ^ (z >> 27)) &* 0x94D0_49BB_1331_11EB
        return z ^ (z >> 31)
    }

    mutating func fingerprint() -> Fingerprint256 {
        Fingerprint256(block0: next(), block1: next(), block2: next(), block3: next())
    }
}

/// Candidates per task. Large enough that the pooled buffers are written with
/// several hundred entries, and well under MetalKernel's default maxN.
private let concurrencyCandidateCount = 512

/// Top-K width used in each task.
private let concurrencyTopK = 8

/// Child tasks per round. More than the default GPU queue depth so calls overlap.
private let concurrencyTaskCount = 16

/// Rounds of the whole task group. Each round uses new seeds.
private let concurrencyRoundCount = 8

// MARK: - Test

@Suite("MetalKernel concurrent use on one instance")
struct MetalKernelConcurrencyTests {

    /// Control: the same (round, task) inputs as the concurrent test, run one call
    /// at a time on the same instance. If this fails, the Metal result is wrong
    /// without any concurrency, so a mismatch here is not a race.
    @Test("serial control: hammingDistanceBatch and hammingTopK on one MetalKernel match ScalarKernel",
          .enabled(if: metalDeviceAvailable))
    func serialCallsOnOneInstanceMatchScalar() {
        guard let metal = MetalKernel() else {
            Issue.record("MetalKernel() returned nil on a host where the availability gate passed")
            return
        }
        let scalar = ScalarKernel()
        var mismatches: [String] = []
        for round in 0..<concurrencyRoundCount {
            for task in 0..<concurrencyTaskCount {
                var rng = ConcurrencySplitMix64(state: (UInt64(round) << 32) | UInt64(task))
                let probe = rng.fingerprint()
                let candidates = (0..<concurrencyCandidateCount).map { _ in rng.fingerprint() }

                let expectedBatch = scalar.hammingDistanceBatch(probe: probe, candidates: candidates)
                let gotBatch = metal.hammingDistanceBatch(probe: probe, candidates: candidates)
                if gotBatch != expectedBatch {
                    mismatches.append("round \(round) task \(task): hammingDistanceBatch")
                }
                let expectedTopK = scalar.hammingTopK(probe: probe, candidates: candidates, k: concurrencyTopK)
                let gotTopK = metal.hammingTopK(probe: probe, candidates: candidates, k: concurrencyTopK)
                let sameTopK = gotTopK.count == expectedTopK.count
                    && zip(gotTopK, expectedTopK).allSatisfy {
                        $0.index == $1.index && $0.distance == $1.distance
                    }
                if !sameTopK {
                    mismatches.append("round \(round) task \(task): hammingTopK")
                }
            }
        }
        #expect(mismatches.isEmpty,
                "serial calls disagreed with ScalarKernel in \(mismatches.count) of \(concurrencyRoundCount * concurrencyTaskCount * 2) checks. First: \(mismatches.first ?? "none")")
    }

    @Test("concurrent hammingDistanceBatch and hammingTopK on one MetalKernel match ScalarKernel",
          .enabled(if: metalDeviceAvailable))
    func concurrentCallsOnOneInstanceMatchScalar() async {
        guard let metal = MetalKernel() else {
            Issue.record("MetalKernel() returned nil on a host where the availability gate passed")
            return
        }
        let scalar = ScalarKernel()

        for round in 0..<concurrencyRoundCount {
            let mismatches: [String] = await withTaskGroup(of: String?.self) { group in
                for task in 0..<concurrencyTaskCount {
                    group.addTask {
                        // Seed = (round, task): distinct, fixed inputs per child task.
                        var rng = ConcurrencySplitMix64(
                            state: (UInt64(round) << 32) | UInt64(task))
                        let probe = rng.fingerprint()
                        let candidates = (0..<concurrencyCandidateCount).map { _ in rng.fingerprint() }

                        let expectedBatch = scalar.hammingDistanceBatch(probe: probe, candidates: candidates)
                        let gotBatch = metal.hammingDistanceBatch(probe: probe, candidates: candidates)
                        if gotBatch != expectedBatch {
                            let firstDiff = zip(gotBatch, expectedBatch).enumerated()
                                .first { $0.element.0 != $0.element.1 }?.offset ?? -1
                            return "round \(round) task \(task): hammingDistanceBatch differs from ScalarKernel at index \(firstDiff)"
                        }

                        let expectedTopK = scalar.hammingTopK(probe: probe, candidates: candidates, k: concurrencyTopK)
                        let gotTopK = metal.hammingTopK(probe: probe, candidates: candidates, k: concurrencyTopK)
                        let sameTopK = gotTopK.count == expectedTopK.count
                            && zip(gotTopK, expectedTopK).allSatisfy {
                                $0.index == $1.index && $0.distance == $1.distance
                            }
                        if !sameTopK {
                            return "round \(round) task \(task): hammingTopK differs from ScalarKernel; got \(gotTopK.map(\.index)) expected \(expectedTopK.map(\.index))"
                        }
                        return nil
                    }
                }
                var collected: [String] = []
                for await message in group {
                    if let message { collected.append(message) }
                }
                return collected
            }

            #expect(mismatches.isEmpty,
                    "round \(round): \(mismatches.count) of \(concurrencyTaskCount) concurrent tasks disagreed with ScalarKernel. First: \(mismatches.first ?? "none")")
        }
    }
}
