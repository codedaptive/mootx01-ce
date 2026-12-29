import Testing
@testable import NeuronKit

// Drift lens (SPEC § 7.5). Tests assert the behavioral claims the spec
// makes — not the implementation. drift quantifies how far distribution
// q has moved from p: Jensen-Shannon (symmetric, bounded — the primary
// signal) and KL D(p‖q) (asymmetric — how surprising q is under p).
// Pure, deterministic (B-5, I-18); total over edge inputs (B-8).

@Suite("Drift lens (SPEC § 7.5)")
struct DriftTests {

    @Test
    func driftPartialOverlapSmoothedIsNonNegative() {
        // CognitionKit Drift.run adds 0.5 per bin to unit counts for before={study,work}
        // and after={work,lab}; normalizing over [lab, study, work] gives 1/7 and 3/7.
        // The pinned KL and JS values are base-2 (bits) divergences, as SubstrateML InformationTheory computes them.
        let p: [Float] = [1.0 / 7, 3.0 / 7, 3.0 / 7]
        let q: [Float] = [3.0 / 7, 1.0 / 7, 3.0 / 7]
        let score = NeuronKit.drift(from: p, to: q)
        #expect(score.klDivergence >= 0)
        #expect(score.jensenShannon >= 0)
        #expect(abs(score.klDivergence - 0.452846) < 1e-4)
        #expect(abs(score.jensenShannon - 0.1078411) < 1e-4)
    }

    // DR-1: identical distributions have zero Jensen-Shannon drift —
    // no shift ⇒ no drift.
    @Test("identical distributions have zero drift")
    func identicalIsZeroDrift() {
        let p: [Float] = [0.5, 0.3, 0.2]
        let score = NeuronKit.drift(from: p, to: p)
        #expect(abs(score.jensenShannon) < 1e-5)
    }

    // DR-2: a clear shift registers more drift than a slight one — JS
    // grows monotonically with separation.
    @Test("a bigger shift drifts more")
    func biggerShiftMoreDrift() {
        let p: [Float] = [0.8, 0.1, 0.1]
        let slight = NeuronKit.drift(from: p, to: [0.7, 0.2, 0.1]).jensenShannon
        let big = NeuronKit.drift(from: p, to: [0.1, 0.1, 0.8]).jensenShannon
        #expect(big > slight)
    }

    // DR-3: maximally disjoint distributions drift the most (mass moved
    // to a bin that was empty).
    @Test("disjoint support is high drift")
    func disjointIsHighDrift() {
        let score = NeuronKit.drift(from: [1.0, 0.0], to: [0.0, 1.0])
        #expect(score.jensenShannon > 0.5)
    }
}
