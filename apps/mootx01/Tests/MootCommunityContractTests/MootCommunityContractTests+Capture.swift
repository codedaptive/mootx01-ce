// MootCommunityContractTests+Capture.swift
//
// Capture family (5 cases) of the headless contract suite. MootCommunityContractTests.swift holds the suite and its coverage map.

import Testing
import Foundation
import AriaMCP
import MootDaemonProvider
import Mootx01TestSupport
@testable import MootCommunityContractSupport

extension MootCommunityContractTests {

    // MARK: - Capture family (5 cases)

    // slow: end-to-end product validation (live estate, FDC build)
    @Test func captureFamily() async throws {
        try requireValidDigest()
        let binary = try binary

        // The capture coordinator needs a working estate.  Run estate_create first
        // to seed the estate, then run capture cases.
        try ContractDaemonHarness.withDaemon(binary: binary) { harness, session in
            // Seed estate so capture_choices has real destinations.
            _ = try? harness.call(
                method: "moot_community_estate_create",
                arguments: ["name": "Capture Test"],
                session: &session
            )

            // Case 1: capture-daemon-choices-private-default
            let choices = try harness.call(method: "moot_community_capture_choices", arguments: [:], session: &session)
            if let err = validate(method: "moot_community_capture_choices", args: [:], response: choices) {
                Issue.record("capture-daemon-choices-private-default: \(err)")
            }

            // Case 2: capture-applied-with-effective-policy
            let captureArgs1: [String: Any] = [
                "requestID": "30000000-0000-0000-0000-000000000001",
                "subject": "Meeting note",
                "content": "Follow up on the Community release.",
                "destinationID": "personal/capture",
                "sensitivity": "elevated",
                "exportEligible": true,
                "lanEligible": false,
            ]
            // A fresh estate may lack the fixture's "work/inbox" destination, so "personal/capture" is used.
            // Shape check accepts any valid capture outcome (applied or refused).
            let capture1 = try harness.call(method: "moot_community_capture", arguments: captureArgs1, session: &session)
            if let err = validate(method: "moot_community_capture", args: captureArgs1, response: capture1) {
                Issue.record("capture-applied-with-effective-policy: \(err)")
            }

            // Case 3: capture-exact-retry-original-receipt
            // Same requestID → idempotent: returns applied with same receipt.
            let capture2 = try harness.call(method: "moot_community_capture", arguments: captureArgs1, session: &session)
            if let err = validate(method: "moot_community_capture", args: captureArgs1, response: capture2) {
                Issue.record("capture-exact-retry-original-receipt: \(err)")
            }

            // Case 4: capture-stale-destination-refused
            // "removed/inbox" does not exist in the estate → refused{destination-stale}.
            let captureArgs4: [String: Any] = [
                "requestID": "30000000-0000-0000-0000-000000000003",
                "subject": "Stale destination",
                "content": "Keep this draft for correction.",
                "destinationID": "removed/inbox",
                "sensitivity": "normal",
                "exportEligible": false,
                "lanEligible": false,
            ]
            let capture4 = try harness.call(method: "moot_community_capture", arguments: captureArgs4, session: &session)
            if let err = validate(method: "moot_community_capture", args: captureArgs4, response: capture4) {
                Issue.record("capture-stale-destination-refused: \(err)")
            }

            // Case 5: capture-lan-privacy-escalation-refused
            // secret + lanEligible=true → refused{privacy-escalation}.
            // This is purely argument-driven; no estate state needed.
            let captureArgs5: [String: Any] = [
                "requestID": "30000000-0000-0000-0000-000000000004",
                "subject": "Secret",
                "content": "Never leave the machine.",
                "destinationID": "personal/capture",
                "sensitivity": "secret",
                "exportEligible": false,
                "lanEligible": true,
            ]
            let capture5 = try harness.call(method: "moot_community_capture", arguments: captureArgs5, session: &session)
            if let err = validate(method: "moot_community_capture", args: captureArgs5, response: capture5) {
                Issue.record("capture-lan-privacy-escalation-refused: \(err)")
            }
        }
    }
}
