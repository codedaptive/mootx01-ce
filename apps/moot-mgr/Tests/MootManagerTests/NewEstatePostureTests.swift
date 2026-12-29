// NewEstatePostureTests.swift
//
// The refusal texts of the new-estate posture and key-custody contract (R-298,
// amending S-209). The rest of the contract (gates a to g, the custody account
// directory, rule P and the S-222 gates) is in the integration target's
// NewEstatePostureTests.swift, NewEstatePostureCustodyTests.swift,
// NewEstatePostureStartTests.swift, NewEstatePostureResolutionTests.swift and
// NewEstatePostureNamedDefaultTests.swift.
//
// Names (R-14): the Rust twin in rust/tests/new_estate_posture_tests.rs carries the
// test's function name in snake_case.

#if canImport(Security)
import Testing
import Foundation
import GeniusLocusKit
@testable import MootManager

// MARK: - The refusal text

@Suite("NewEstatePosture: custody refusals (gates d, f) and the refusal text")
struct NewEstatePostureCustodyTests {

    /// The refusal texts (contract Errors section). The Swift mapping lives in
    /// `HTTPReadAPI.adminErrorDetail`, and the Rust twin must match these strings.
    @Test("the refusal texts match the contract")
    func refusalTextIsPinned() {
        #expect(HTTPReadAPI.adminErrorDetail(.estateKeyUnavailable(detail: "malformed key item"))
            == "estate key unavailable: malformed key item; no estate was created")
        #expect(HTTPReadAPI.adminErrorDetail(.insideInstallTree(refusal: .insideInstallTree(
            path: URL(fileURLWithPath: "/x/.mootx01/estates"),
            tree: URL(fileURLWithPath: "/x/.mootx01"))))
            == "refused: /x/.mootx01/estates is inside /x/.mootx01, which uninstall removes; choose a path outside it")
    }
}
#endif
