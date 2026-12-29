// CommunityTransferToolGateTests.swift
//
// Pins the transfer-tool gate: with no transfer coordinator injected,
// CommunityContractDispatch lists none of the nine transfer tools.
// Unit, not integration: the dispatch is built from values only (no estate,
// coordinator or disk).

import Testing
import Foundation
@testable import MootCommunityDaemon

@Suite("CommunityTransferToolGate")
struct CommunityTransferToolGateTests {

    // MARK: - transfer tools absent without coordinator

    @Test("D1-T2: transfer tools absent from communityToolList when coordinator is nil")
    func transferToolsGated() async throws {
        // Build dispatch with no transfer coordinator (default init; no transfer tools).
        let dispatch = CommunityContractDispatch(
            state: CommunityProviderState(
                instanceIdentifier: UUID(),
                estateIdentifier: UUID()
            )
        )
        let names = Set(dispatch.communityToolList.map { $0.name })
        let transferNames = [
            "moot_community_transfer_import_source",
            "moot_community_transfer_import_plan",
            "moot_community_transfer_import_execute",
            "moot_community_transfer_export_destination",
            "moot_community_transfer_export_scopes",
            "moot_community_transfer_export_plan",
            "moot_community_transfer_export_execute",
            "moot_community_transfer_job_status",
            "moot_community_transfer_job_cancel",
        ]
        for name in transferNames {
            #expect(!names.contains(name), "Tool \(name) should not appear without coordinator")
        }
    }
}
