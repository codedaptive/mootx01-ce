// SensitivityInheritanceConsolidationTests.swift
//
// Sensitivity inheritance tests at the GeniusLocusKit layer (§D.1, §D.3).
//
// What is covered:
//
//   1. Mixed-sensitivity cluster → vague drawer carries max constituent
//      sensitivity (new-cluster path in ConsolidationCycle.swift).
//
//   2. Fold-in monotone ceiling: a fold-in that adds normal items to a
//      restricted vague item must not lower the tier (the v2 must still
//      carry restricted).
//
//   3. Secret vague item invisible to vagueRecall: after a secret cluster
//      consolidates, its vague item must not appear in hop-1 vagueRecall
//      results (the ≤ .elevated ceiling added in §D.3).
//
//   4. Lineage tunnels carry the stamp: the _consolidated_from tunnels
//      written for a restricted cluster carry at least restricted tier.
//
//   5. Privacy marks inherit (ruling V3 A): a vague drawer built from a
//      vault-class drawer (operational bit 30) carries bit 30 and the
//      stricter access (born private, max sensitivity), on the new-cluster
//      path and on a fold-in whose folded item is the vault drawer.
//
// Tests use the same estate provisioning pattern as ConsolidationCycleTests.
//
// Items 1, 2 and 5 live in SensitivityInheritanceConsolidationTests+Inheritance.swift;
// item 3, the repair prologue and the off-tier read-up in
// SensitivityInheritanceConsolidationTests+RecallAndRepair.swift.

import Testing
import EngramLib
import Foundation
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import SynapseKit
import SubstrateTypes
import GeniusLocusKitTestSupport
@testable import SubstrateML
@testable import GeniusLocusKit

@Suite("Sensitivity inheritance — consolidation + vague recall ceiling (§D.1, §D.3)")
struct SensitivityInheritanceConsolidationTests {
    private static let captureNow = Date(timeIntervalSince1970: 1_709_618_828)

    private let modelID = "test-model-v1"

    func openEstate() async throws -> (GeniusLocusKit, EstateHandle) {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "sensitivity-consolidation-tests")
        let config = EstateConfiguration(estateID: UUID(), backend: .inMemory)
        let storage = InMemoryStorage(configuration: config)
        let params = EstateProvisionParams(
            estateName: "Sensitivity Consolidation Test Estate",
            kind: .glk,
            zoomWindowLow: 1,
            zoomWindowHigh: 10,
            frameworkProfile: "KnowledgeWork",
            syncMode: .none,
            lifetime: .ephemeral
        )
        let handle = try await kit.provision(
            newDatabase: try await newEstateDatabase(storage),
            storage: storage, owner: owner, params: params,
            embeddingModels: [.deterministic], now: fixedReferenceTime)
        return (kit, handle)
    }

    // Near-identical bodies clusterable by fingerprint.
    let clusterBodies = [
        "Project Falcon deadline moved to March. Falcon deploy target is the staging cluster. Maria owns the Falcon rollout checklist.",
        "Project Falcon deadline moved to March. Falcon deploy target is the staging cluster. Maria owns the Falcon rollout checklist now.",
        "Project Falcon deadline moved to March again. Falcon deploy target is the staging cluster. Maria owns the Falcon rollout checklist.",
        "Project Falcon deadline moved to March. Falcon deploy target remains the staging cluster. Maria owns the Falcon rollout checklist.",
    ]

    func captureItem(
        body: String,
        sensitivity: AdjectiveSensitivity = .normal,
        featureFlags: DrawerFeatureFlags = [],
        exportability: AdjectiveExportability = .private_,
        channel: CaptureChannel = .typed,
        kit: GeniusLocusKit,
        handle: EstateHandle
    ) async throws -> String {
        let frame = CaptureFrame(
            content: body,
            channel: channel,
            room: "inbox",
            latticeAnchor: LatticeAnchor.udc("000"),
            addedBy: "sensitivity-test",
            embeddingModelID: modelID,
            sensitivity: sensitivity,
            featureFlags: featureFlags,
            exportability: exportability
        )
        return try await kit.capture(handle, frame, now: Self.captureNow).id
    }
}
