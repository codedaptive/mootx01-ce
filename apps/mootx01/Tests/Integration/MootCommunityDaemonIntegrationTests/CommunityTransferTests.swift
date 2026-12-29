// CommunityTransferTests.swift
//
// Transfer endpoint tests.
//
// Tests the nine transfer tools registered through CommunityContractDispatch
// against a real in-memory estate (GeniusLocusKit + InMemoryStorage) and
// real temp directories so no on-disk estate state persists between tests.
// Integration, not unit: real temp directories, an in-memory GLK estate and the real transfer coordinator.
//
// Acceptance coverage:
//
//   nine transfer tools appear in communityToolList when coordinator is injected
//   (the gate, transfer tools absent when coordinator is nil, is in CommunityTransferToolGateTests.swift)
//   importSource returns selected{format:"MOOT JSON"} for a valid seed file
//   importPlan classifies mixed file (valid+duplicate+invalid) correctly, zero estate mutation
//   importPlan estimatedTransferCount+policyExclusionCount <= candidateCount (invariant)
//   importExecute commits exactly estimatedTransferCount records
//   exportScopes returns scopes with real candidate counts
//   exportPlan count invariant + no estate mutation (plan-only)
//   exportExecute writes MOOT JSON output file; output is parseable
//   stale plan (mutate estate between plan and execute) → plan-stale
//   jobStatus stable across new coordinator instance (survives restart)
//   cancel before commit → cancelled or alreadyComplete
//   exact planToken re-submit → same jobID, no duplicate estate work
//   malformed/unknown argument fields fail closed (error thrown)
//   contract shape validation (outcome discriminator present on every response)
//   export excludes policy-ineligible (.private_) drawers from eligible-all scope
//
// The suite and its tool-list test live here; the other tests live in the
// CommunityTransferTests+<Behaviour>.swift extension files beside it, and the shared
// helpers in CommunityTransferTestsSupport.swift.

import Testing
import Foundation
@testable import MootCommunityDaemon
import AriaMCP
import Mootx01TestSupport
import LocusKit
import GeniusLocusKit
import VaultKit
import PersistenceKit
import PersistenceKitInMemory

// MARK: - Tests

@Suite("CommunityTransfer (CORE-07)")
struct CommunityTransferTests {

    // MARK: - nine transfer tools in communityToolList

    @Test("D1-T1: nine transfer tools appear in communityToolList when coordinator is injected")
    func transferToolsInList() async throws {
        let scratch = try await TransferScratch()
        defer { scratch.remove() }
        let dispatch = scratch.makeDispatch()
        let names = Set(dispatch.communityToolList.map { $0.name })
        let expected: Set<String> = [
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
        for name in expected {
            #expect(names.contains(name), "Missing transfer tool: \(name)")
        }
        #expect(expected.isSubset(of: names))
    }
}
