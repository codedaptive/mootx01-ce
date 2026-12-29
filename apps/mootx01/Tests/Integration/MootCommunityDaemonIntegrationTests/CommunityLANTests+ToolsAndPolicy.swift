// CommunityLANTests+ToolsAndPolicy.swift
//
// LAN tool list and gate, default-off status, ledger policy counts, and lan_start with authority (CORE-08).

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

    @Test("E8-T1: five LAN tools appear in communityToolList when coordinator is injected")
    func lanToolsAppearsWhenInjected() async throws {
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
        let lanNames = dispatch.communityToolList.map(\.name).filter { $0.hasPrefix("moot_community_lan_") }
        #expect(lanNames.count == 5, "expected 5 LAN tools, got \(lanNames.count)")
        #expect(lanNames.contains("moot_community_lan_status"))
        #expect(lanNames.contains("moot_community_lan_policy"))
        #expect(lanNames.contains("moot_community_lan_start"))
        #expect(lanNames.contains("moot_community_lan_stop"))
        #expect(lanNames.contains("moot_community_lan_refresh_eligibility"))
    }

    @Test("E8-T2: LAN tools absent from communityToolList when coordinator is nil (B1-R16 gate)")
    func lanToolsAbsentWhenNil() async throws {
        let dispatch = CommunityContractDispatch(
            state: CommunityProviderState(instanceIdentifier: UUID(), estateIdentifier: UUID())
        )
        let lanNames = dispatch.communityToolList.map(\.name).filter { $0.hasPrefix("moot_community_lan_") }
        #expect(lanNames.isEmpty, "expected no LAN tools when coordinator is nil, got: \(lanNames)")
    }

    @Test("E8-T3: fresh coordinator status = stopped (frozen-policy default-off)")
    func freshCoordinatorIsStopped() async throws {
        let scratch = try LANScratch()
        defer { scratch.remove() }

        let coord = scratch.makeCoordinator()
        let result = await coord.status()
        #expect(discriminator(result) == "stopped", "expected stopped, got \(result)")
    }

    @Test("E8-T4: lan_policy returns correct eligible/ineligible counts from ledger")
    func policyCountsFromLedger() async throws {
        let scratch = try LANScratch()
        defer { scratch.remove() }

        try scratch.writeLedger([
            ("a", "rec-a", "normal",     true,  true),   // eligible
            ("b", "rec-b", "elevated",   true,  true),   // eligible
            ("c", "rec-c", "normal",     true,  true),   // eligible
            ("d", "rec-d", "restricted", true,  true),   // ineligible: sensitivity
            ("e", "rec-e", "normal",     false, true),   // ineligible: exportEligible
            ("f", "rec-f", "normal",     true,  false),  // ineligible: lanEligible
            ("g", "rec-g", "secret",     false, false),  // ineligible: all three
        ])

        let coord = scratch.makeCoordinator()
        let result = await coord.policy()

        #expect(intField(result, "eligibleCount") == 3,
                "eligibleCount should be 3, got \(result)")
        #expect(intField(result, "ineligibleCount") == 4,
                "ineligibleCount should be 4, got \(result)")
        #expect(stringField(result, "policyDescription") != nil,
                "policyDescription should be present")
    }

    @Test("E8-T5: lan_start returns started{endpoint,authentication:valid} with authority")
    func lanStartReturnsStartedWithAuthority() async throws {
        let scratch = try LANScratch()
        defer { scratch.remove() }

        let coord = scratch.makeCoordinator(hasAuthority: true)
        let result = await coord.start()

        #expect(discriminator(result) == "started", "expected started, got \(result)")
        #expect(stringField(result, "endpoint")?.hasPrefix("http://") == true,
                "endpoint should be http://, got \(result)")
        #expect(stringField(result, "authentication") == "valid",
                "authentication should be valid, got \(result)")

        let status = await coord.status()
        #expect(discriminator(status) == "active",
                "status should be active after start, got \(status)")
        _ = await coord.stop()
    }
}
