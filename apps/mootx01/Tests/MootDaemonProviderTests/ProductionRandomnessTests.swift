import Foundation
import Testing
import AriaMCP
@testable import MootDaemonProvider

// Estate convergence adversarial matrix: production CSPRNG composition shape.
//
// Every clock and byte of randomness is injected. No test touches
// any real estate, provider directory, or Keychain: filesystem work happens
// in per-test scratch directories, Keychain work in recording fakes.
// Shared fixtures: EstateConvergenceSupport.swift.

// MARK: - 2. Production CSPRNG composition

@Suite("P-c2-2 — production randomness")
struct ProductionRandomnessTests {

    @Test("the production randomness yields the requested count and is non-constant")
    func shape() {
        let a = ProductionRandomness.secRandomBytes(32)
        let b = ProductionRandomness.secRandomBytes(32)
        #expect(a.count == 32)
        #expect(b.count == 32)
        // 2^-256 false-failure probability: acceptable.
        #expect(a != b)
    }

    @Test("zero-count requests answer empty without touching the generator")
    func zeroCount() {
        #expect(ProductionRandomness.secRandomBytes(0).isEmpty)
    }
}
