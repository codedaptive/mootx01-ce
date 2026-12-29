// MootProductIdentity+KeychainTests.swift — the Keychain literals SPEC I-5 holds stable.

import Foundation
import Testing
@testable import MootProductIdentity

extension MootProductIdentityTests {
    /// SPEC I-5 holds these vendor-root Keychain values stable because existing
    /// items are keyed by them. Fixture parity alone cannot catch changing both
    /// a constant and its fixture, so pin the literals themselves.
    @Test func keychainStringsArePinnedToTheirLiterals() {
        #expect(MootProductIdentity.Keychain.estateKeyService == "com.codedaptive.mootx01")
        #expect(MootProductIdentity.Keychain.sharedAccessGroup == "com.codedaptive.mootx01.shared")
    }
}
