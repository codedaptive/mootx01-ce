import Foundation
import Testing
@testable import LocusKit

@Suite struct EstateErrorTextTests {
    @Test(arguments: [
        (EstateError.substrateUnavailable("disk full"), "SubstrateUnavailable: disk full"),
        (.substrateUnavailable("say \"hi\""), "SubstrateUnavailable: say \"hi\""),
        (.manifestMismatch(key: "bitmap_layout_version", found: "2", expected: "1"),
         "ManifestMismatch: key='bitmap_layout_version' found='2' expected='1'"),
        (.emptyOwnerIdentifier, "EmptyOwnerIdentifier"),
        (.identityKeyExists(estateID: UUID(uuidString: "3f2a1b4c-5d6e-4f70-8a9b-0c1d2e3f4a5b")!),
         "estate 3f2a1b4c-5d6e-4f70-8a9b-0c1d2e3f4a5b already has a stored identity key"),
        (.identityKeyUnavailable(estateID: UUID(uuidString: "3f2a1b4c-5d6e-4f70-8a9b-0c1d2e3f4a5b")!, reason: .notFederating),
         "estate 3f2a1b4c-5d6e-4f70-8a9b-0c1d2e3f4a5b was opened without federation; it has no signing identity"),
        (.identityKeyUnavailable(estateID: UUID(uuidString: "3f2a1b4c-5d6e-4f70-8a9b-0c1d2e3f4a5b")!, reason: .absent),
         "estate 3f2a1b4c-5d6e-4f70-8a9b-0c1d2e3f4a5b has no identity key in its key store"),
        (.identityKeyUnavailable(estateID: UUID(uuidString: "3f2a1b4c-5d6e-4f70-8a9b-0c1d2e3f4a5b")!,
                                 reason: .mismatch(manifestPublicKey: "AAAA", storedPublicKey: "BBBB")),
         "estate 3f2a1b4c-5d6e-4f70-8a9b-0c1d2e3f4a5b identity key does not match the manifest ed25519_public_key (manifest AAAA, stored BBBB)"),
        // Keychain status is Swift-only; Rust has no Keychain error case.
        (.keychainError(status: -25300), "keychainError(status: -25300)")
    ])
    func estateErrorTextMatchesRust(_ row: (EstateError, String)) {
        #expect(String(describing: row.0) == row.1)
    }
}
