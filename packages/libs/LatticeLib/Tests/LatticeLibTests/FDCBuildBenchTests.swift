// FDCBuildBenchTests.swift — per-phase timing of the FDC bundle first load.
//
// Gated on FDC_BUILD_BENCH=1. Without it the test returns at once, so the
// normal suite pays nothing. With it, every phase runs `repetitions` times over
// the real bundle resources and the medians are printed to the test log.
//
//   FDC_BUILD_BENCH=1 make test-one DIR=packages/libs/LatticeLib \
//       SWIFT_TEST_ARGS="--filter FDCBuildBench"
//
// Release: add `-c release -Xswiftc -enable-testing` to SWIFT_TEST_ARGS.
//
// Phase names: P0 decode and P1 flatten are the FDC.makeBundle phases;
// M1 intern, M2 sigTermIDs, M3 indexByID, M4 idf, M5 norms, M6 sourceTermIDs
// and ownIDF are the FDCMatcher build phases. The bench calls the same
// internal functions the production build calls, so the numbers describe
// production code.

import Foundation
import Testing
@testable import LatticeLib

@Suite("FDC build bench (gated by FDC_BUILD_BENCH=1)")
struct FDCBuildBenchTests {

    private static let repetitions = 5

    @Test("per-phase medians of the FDC bundle build")
    func benchPhases() {
        guard ProcessInfo.processInfo.environment["FDC_BUILD_BENCH"] == "1" else { return }

        var samples: [String: [Double]] = [:]
        func record(_ phase: String, _ ms: Double) { samples[phase, default: []].append(ms) }
        // Keeps the phase outputs live so a release optimiser cannot drop them.
        var sink = 0

        for _ in 0..<Self.repetitions {
            let lex = Self.timed { FDC.decodeLexicon() }
            let frm = Self.timed { FDC.decodeFrame() }
            let sig = Self.timed { FDC.decodeSignatures() }
            let rnk = Self.timed { FDC.decodeSemanticRanker() }
            guard let lexicon = lex.value, let frame = frm.value,
                  let sigs = sig.value, let ranker = rnk.value else {
                Issue.record("FDC resources failed to decode; bench aborted")
                return
            }
            record("P0 decode Lexicon", lex.ms)
            record("P0 decode FDCFrame", frm.ms)
            record("P0 decode FDCSignatures", sig.ms)
            record("P0 decode semantic ranker", rnk.ms)

            let p1 = Self.timed { FDC.flattenSignatures(sigs) }
            let terms = p1.value.terms
            let sources = p1.value.sources
            record("P1 flatten", p1.ms)

            let m1 = Self.timed { FDCMatcher.internTerms(signatures: terms) }
            let m2 = Self.timed { FDCMatcher.signatureTermIDs(terms, termToID: m1.value) }
            let m3 = Self.timed {
                FDCMatcher.invertIndex(m2.value, termCount: m1.value.count)
            }
            let m4 = Self.timed { FDCMatcher.idfTable(m2.value, termCount: m1.value.count) }
            let m5 = Self.timed {
                FDCMatcher.norms(terms, codes: m3.value.codes,
                                 postings: m3.value.postings, idfDense: m4.value.dense)
            }
            let m6 = Self.timed { FDCMatcher.sourceTables(sources, termToID: m1.value) }
            record("M1 intern", m1.ms)
            record("M2 sigTermIDs", m2.ms)
            record("M3 indexByID", m3.ms)
            record("M4 idf", m4.ms)
            record("M5 norms", m5.ms)
            record("M6 sourceTermIDs+ownIDF", m6.ms)
            record("sum M1..M6", m1.ms + m2.ms + m3.ms + m4.ms + m5.ms + m6.ms)

            let initT = Self.timed {
                FDCMatcher(lexicon: lexicon, frame: frame, signatures: terms,
                           sourceSignatures: sources, stopThreshold: FDC.stopThreshold,
                           scoreMode: .idf, useHierarchicalResolution: true,
                           semanticRanker: ranker)
            }
            record("total init (FDCMatcher.init)", initT.ms)
            record("parts excl. ranker (per-rep sum)",
                   lex.ms + frm.ms + sig.ms + p1.ms + initT.ms)

            let bundleT = Self.timed { FDC.makeBundle() }
            record("total bundle (FDC.makeBundle)", bundleT.ms)

            sink &+= m3.value.indexByID.count &+ m5.value.sigNorm.count
                &+ m6.value.sourceTermIDs.count
            sink &+= initT.value.termToID.count &+ (bundleT.value?.version.count ?? 0)
        }

        // Reports the optimiser setting, not the DEBUG flag: a release run may
        // define DEBUG so that test-only seams in other files compile. The
        // assert body runs only in an assertion-enabled (-Onone) build.
        var assertionsEnabled = false
        assert({ assertionsEnabled = true; return true }())
        let config = assertionsEnabled ? "debug (-Onone)" : "optimised (-O)"

        let order = [
            "P0 decode Lexicon", "P0 decode FDCFrame", "P0 decode FDCSignatures",
            "P0 decode semantic ranker", "P1 flatten", "M1 intern", "M2 sigTermIDs",
            "M3 indexByID", "M4 idf", "M5 norms", "M6 sourceTermIDs+ownIDF",
            "sum M1..M6", "total init (FDCMatcher.init)",
            "parts excl. ranker (per-rep sum)", "total bundle (FDC.makeBundle)",
        ]
        print("FDC build bench, config=\(config), repetitions=\(Self.repetitions), median ms")
        for phase in order {
            let median = Self.median(samples[phase] ?? [])
            print("  \(phase)\t\(String(format: "%.2f", median))")
        }
        print("  sink=\(sink)")
    }

    /// Runs `body` once and returns its value with the elapsed wall time in ms.
    private static func timed<T>(_ body: () -> T) -> (value: T, ms: Double) {
        let start = ContinuousClock.now
        let value = body()
        let components = start.duration(to: ContinuousClock.now).components
        let ms = Double(components.seconds) * 1_000 + Double(components.attoseconds) / 1e15
        return (value, ms)
    }

    private static func median(_ values: [Double]) -> Double {
        guard !values.isEmpty else { return .nan }
        let sorted = values.sorted()
        return sorted[sorted.count / 2]
    }
}
