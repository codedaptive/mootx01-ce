import Foundation
import Testing
import AriaMCP
@testable import MootDaemonProvider

// MARK: - Preference record and store tests
//
// Covers the preference policy:
//   MAC: domain separation, constant-time verify, exact key set

// MARK: - Domain separation from lease and grant MACs

@Suite("ProviderPreference P2 domain separation from lease and grant")
struct PreferenceDomainSeparationTests {

    @Test("the preference domain constant string is the expected value")
    func domainConstantValue() {
        // The domain string is committed to the self-report digest; this test
        // catches an accidental rename before the digest test does.
        #expect(providerPreferenceDomain == "MOOTX01-PROVIDER-PREFERENCE-v1")
    }

}
