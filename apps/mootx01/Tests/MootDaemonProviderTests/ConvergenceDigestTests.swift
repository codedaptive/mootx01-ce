import Foundation
import Testing
import AriaMCP
@testable import MootDaemonProvider

// Estate convergence adversarial matrix: self-report digest coverage of the new contract
// elements.
//
// Every clock and byte of randomness is injected. No test touches
// any real estate, provider directory, or Keychain: filesystem work happens
// in per-test scratch directories, Keychain work in recording fakes.
// Shared fixtures: EstateConvergenceSupport.swift.

// MARK: - 8. Self-report digest covers the new contract

@Suite("Self-report digest — migration contract coverage")
struct ConvergenceDigestTests {

    @Test("the digest input covers grant domain, receipt domain, census dispositions, and migration steps")
    func digestCoverage() {
        let text = String(decoding: ProviderSelfReport.digestInput(), as: UTF8.self)
        #expect(text.contains(MigrationGrantEnvelope.grantDomain))
        #expect(text.contains(MigrationReceipt.receiptDomain))
        #expect(text.contains("multiple-estates-hard-stop"))
        #expect(text.contains("awaiting-migration-grant"))
    }

}
