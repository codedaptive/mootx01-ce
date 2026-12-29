// MootCommunityContractTests+Identity.swift
//
// Identity family (2 cases) of the headless contract suite. MootCommunityContractTests.swift holds the suite and its coverage map.

import Testing
import Foundation
import AriaMCP
import MootDaemonProvider
import Mootx01TestSupport
@testable import MootCommunityContractSupport

extension MootCommunityContractTests {

    // MARK: - Identity family (2 cases)

    /// Identity — verify contractID, contractVersion, and fixtureDigest.
    // slow: end-to-end product validation (live estate, FDC build)
    @Test func identityFamily() async throws {
        try requireValidDigest()
        let binary = try binary
        let expectedDigest = ContractFixtures.digest

        let harness = try await SharedContractDaemon.shared.harness(binary: binary)
        var session = try harness.authenticate()
        // Case 1: identity-exact-match
        // The daemon must report the frozen digest exactly.
        let response = try harness.call(
            method: "moot_community_contract_identity",
            arguments: [:],
            session: &session
        )
        if let err = validate(
            method: "moot_community_contract_identity",
            args: [:],
            response: response
        ) {
            Issue.record("identity-exact-match: \(err)")
        }

        // Case 2: identity-digest-mismatch (client-side check).
        // The daemon always returns the correct digest.  This case exercises
        // the CLIENT's detection of a wrong digest: we simulate a tampered
        // response and verify the semantic check throws.
        var tampered = response
        tampered["fixtureDigest"] = "0000000000000000000000000000000000000000000000000000000000000000"
        do {
            try semanticChecks(
                method: "moot_community_contract_identity",
                args: [:],
                response: tampered,
                digest: expectedDigest
            )
            Issue.record("identity-digest-mismatch: expected semanticChecks to throw on zero digest")
        } catch {
            // Expected: the tampered digest must be detected.
        }
    }
}
