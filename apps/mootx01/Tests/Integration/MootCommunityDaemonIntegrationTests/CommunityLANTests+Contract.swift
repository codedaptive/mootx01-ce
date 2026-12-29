// CommunityLANTests+Contract.swift
//
// lan_start without authority is denied, unknown fields fail closed, and every response carries its discriminator (CORE-08).

import Testing
import Foundation
@testable import MootCommunityDaemon
import AriaMCP

#if canImport(Glibc)
import Glibc
#else
import Darwin
#endif

extension CommunityLANTests {

    @Test("E8-T18: lan_start denied without authority returns denied{lan-authority-missing}")
    func startDeniedWithoutAuthority() async throws {
        let scratch = try LANScratch()
        defer { scratch.remove() }

        let coord = scratch.makeCoordinator(hasAuthority: false)
        let result = await coord.start()
        #expect(discriminator(result) == "denied", "expected denied, got \(result)")
        #expect(stringField(result, "reason") == "lan-authority-missing",
                "reason should be lan-authority-missing, got \(result)")
    }

    @Test("E8-T19: unknown argument fields fail closed (invalidParams)")
    func unknownFieldsFailClosed() async throws {
        let scratch = try LANScratch()
        defer { scratch.remove() }

        let coord = scratch.makeCoordinator()
        let dispatch = CommunityContractDispatch(
            state: CommunityProviderState(instanceIdentifier: UUID(), estateIdentifier: UUID()),
            lifecycle: nil,
            capture: nil,
            review: nil,
            obsidian: nil,
            transfer: nil,
            lan: coord
        )

        // Empty-argument endpoints must throw invalidParams when given extra fields.
        await #expect(throws: (any Error).self) {
            _ = try await dispatch.dispatch(
                name: "moot_community_lan_status",
                arguments: .object(["unexpectedField": .string("value")]), recallPolicy: .noGrant
            )
        }
        await #expect(throws: (any Error).self) {
            _ = try await dispatch.dispatch(
                name: "moot_community_lan_start",
                arguments: .object(["unknown": .bool(true)]), recallPolicy: .noGrant
            )
        }
    }

    @Test("E8-T20: every LAN response carries the required discriminator field")
    func contractShapeValidation() async throws {
        let scratch = try LANScratch()
        defer { scratch.remove() }

        let coord = scratch.makeCoordinator()

        // lan_status: state field.
        let statusResult = await coord.status()
        #expect(discriminator(statusResult) != nil,
                "lan_status must have state, got \(statusResult)")

        // lan_policy: eligibleCount + ineligibleCount + policyDescription.
        let policyResult = await coord.policy()
        #expect(intField(policyResult, "eligibleCount") != nil)
        #expect(intField(policyResult, "ineligibleCount") != nil)
        #expect(stringField(policyResult, "policyDescription") != nil)

        // lan_start: outcome field.
        let startResult = await coord.start()
        #expect(discriminator(startResult) != nil,
                "lan_start must have outcome, got \(startResult)")

        // lan_stop: outcome field.
        let stopResult = await coord.stop()
        #expect(discriminator(stopResult) != nil,
                "lan_stop must have outcome, got \(stopResult)")

        // lan_refresh_eligibility: outcome field.
        let refreshResult = await coord.refreshEligibility()
        #expect(discriminator(refreshResult) != nil,
                "lan_refresh_eligibility must have outcome, got \(refreshResult)")
    }
}
