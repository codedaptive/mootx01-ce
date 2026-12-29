// MootCommunityContractTests+ProductionComposition.swift
//
// Production composition smoke test (P-01) of the headless contract suite. MootCommunityContractTests.swift holds the suite and its coverage map.

import Testing
import Foundation
import AriaMCP
import MootDaemonProvider
import Mootx01TestSupport
@testable import MootCommunityContractSupport

extension MootCommunityContractTests {

    // P-01: Production composition smoke test.
    //
    // Verify that tools/list via the AUTHENTICATED first-party lane returns all 35
    // community tools.  This certifies that CommunityResidentMain.makeCommunityDispatch
    // wires all six coordinator families (lifecycle, capture,
    // review, obsidian, transfer, lan) — not just the identity tool.
    //
    // If the production daemon omits a coordinator family, communityToolList shrinks
    // below 35 and this test fails.
    // slow: end-to-end product validation (live estate, FDC build)
    @Test func productionCompositionSmoke() async throws {
        let binary = try binary

        let harness = try await SharedContractDaemon.shared.harness(binary: binary)
        var session = try harness.authenticate()
        // This contract host intentionally installs Community only. Its
        // authenticated list must therefore be exactly the frozen 35-name
        // Community catalog; a full resident composition additionally
        // carries the independent stable-provider 26-name catalog.
        let toolNames = try harness.listTools(session: &session)
        let expectedNames = Set((ContractFixtures.contract["endpoints"] as? [[String: Any]] ?? [])
            .compactMap { $0["name"] as? String })
        #expect(expectedNames.count == 35)
        #expect(Set(toolNames) == expectedNames)
        #expect(toolNames.count == expectedNames.count)
    }
}
