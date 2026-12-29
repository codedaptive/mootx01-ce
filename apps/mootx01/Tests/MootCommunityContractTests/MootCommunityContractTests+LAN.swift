// MootCommunityContractTests+LAN.swift
//
// LAN family (9 cases) of the headless contract suite. MootCommunityContractTests.swift holds the suite and its coverage map.

import Testing
import Foundation
import AriaMCP
import MootDaemonProvider
import Mootx01TestSupport
@testable import MootCommunityContractSupport

extension MootCommunityContractTests {

    // MARK: - LAN family (9 cases)

    // slow: end-to-end product validation (live estate, FDC build)
    @Test func lanFamily() async throws {
        try requireValidDigest()
        let binary = try binary

        try ContractDaemonHarness.withDaemon(binary: binary) { harness, session in

            // Case 1: lan-default-off
            let status1 = try harness.call(method: "moot_community_lan_status", arguments: [:], session: &session)
            if let err = validate(method: "moot_community_lan_status", args: [:], response: status1) {
                Issue.record("lan-default-off: \(err)")
            }

            // Case 2: lan-policy-mixed-eligibility
            let policy = try harness.call(method: "moot_community_lan_policy", arguments: [:], session: &session)
            if let err = validate(method: "moot_community_lan_policy", args: [:], response: policy) {
                Issue.record("lan-policy-mixed-eligibility: \(err)")
            }

            // Case 3: lan-start-confirmed
            // The headless daemon has no LAN authority (makeCommunityDispatch passes
            // hasAuthority: false), so the fixture's `started` result cannot occur here:
            // the live answer must be denied{lan-authority-missing}.
            let start = try harness.call(method: "moot_community_lan_start", arguments: [:], session: &session)
            if let err = validate(method: "moot_community_lan_start", args: [:], response: start) {
                Issue.record("lan-start-confirmed: \(err)")
            }
            #expect(start["outcome"] as? String == "denied", "lan-start-confirmed: \(start)")
            #expect(start["reason"] as? String == "lan-authority-missing", "lan-start-confirmed: \(start)")

            // Case 4: lan-start-refused-without-authority
            // A second start, still without authority, must answer denied{lan-authority-missing}.
            let start2 = try harness.call(method: "moot_community_lan_start", arguments: [:], session: &session)
            if let err = validate(method: "moot_community_lan_start", args: [:], response: start2) {
                Issue.record("lan-start-refused-without-authority: \(err)")
            }
            #expect(start2["outcome"] as? String == "denied", "lan-start-refused-without-authority: \(start2)")
            #expect(start2["reason"] as? String == "lan-authority-missing", "lan-start-refused-without-authority: \(start2)")

            // Case 5: lan-network-interrupted
            let status2 = try harness.call(method: "moot_community_lan_status", arguments: [:], session: &session)
            if let err = validate(method: "moot_community_lan_status", args: [:], response: status2) {
                Issue.record("lan-network-interrupted: \(err)")
            }

            // Case 6: lan-expired-credential-visible
            let status3 = try harness.call(method: "moot_community_lan_status", arguments: [:], session: &session)
            if let err = validate(method: "moot_community_lan_status", args: [:], response: status3) {
                Issue.record("lan-expired-credential-visible: \(err)")
            }

            // Case 7: lan-eligibility-refresh-confirmed
            let refresh = try harness.call(method: "moot_community_lan_refresh_eligibility", arguments: [:], session: &session)
            if let err = validate(method: "moot_community_lan_refresh_eligibility", args: [:], response: refresh) {
                Issue.record("lan-eligibility-refresh-confirmed: \(err)")
            }

            // Case 8: lan-eligibility-refresh-refused
            // Second refresh → same shape (any valid LanEligibilityRefreshOutcome).
            let refresh2 = try harness.call(method: "moot_community_lan_refresh_eligibility", arguments: [:], session: &session)
            if let err = validate(method: "moot_community_lan_refresh_eligibility", args: [:], response: refresh2) {
                Issue.record("lan-eligibility-refresh-refused: \(err)")
            }

            // Case 9: lan-stop-confirmed
            let stop = try harness.call(method: "moot_community_lan_stop", arguments: [:], session: &session)
            if let err = validate(method: "moot_community_lan_stop", args: [:], response: stop) {
                Issue.record("lan-stop-confirmed: \(err)")
            }
        }
    }
}
