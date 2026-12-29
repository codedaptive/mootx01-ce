// ConsolidationCycleTests.swift
//
// Consolidation sweep and vague recall acceptance coverage for the GLK layer (SPEC_CONSOLIDATION_VAGUE_RECALL):
//   AC-2 (shrinkage): Fast Recall's default excludes exactly the represented
//         constituents and admits the vague item.
//   AC-3 (bounded two-hop): vagueRecall never hydrates more than K per hit /
//         M total.
//   AC-5 (supersession containment): consolidation supersedes NOTHING — every
//         constituent keeps its state; only bit 21 changes.
//   AC-7 (scheduling): the sweep is invocation-only — nothing here runs from
//         a capture path (structural: the sweep is an explicit call).
// Plus: D5 minimum-cluster rejection and sweep idempotence.
//
// Baseline fixtures sweep with an injected `now` 91 days after capture.
// Boundary fixtures plant fixed filing and recall-trace instants in storage
// and inject the same epoch-millisecond clock as the Rust twins.

import Testing
import struct ContextDistillLib.ReferenceExpansionLimits
import MootProductIdentity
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

@Suite("Consolidation sweep + vague recall (GLK layer)")
struct ConsolidationCycleTests {
    private static let captureNow = Date(timeIntervalSince1970: 1_709_618_828)

    private let modelID = "test-model-v1"

    /// Provision a full GLK estate (Corpus + VectorStore mounted) — the
    /// production shape; the expunge-based defrag path requires the corpus
    /// registration for its cross-kit vector deletes.
    func openEstate() async throws -> (GeniusLocusKit, EstateHandle, Void) {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "owner-consolidation-tests")
        let config = EstateConfiguration(estateID: UUID(), backend: .inMemory)
        let storage = InMemoryStorage(configuration: config)
        let params = EstateProvisionParams(
            estateName: "Consolidation Test Estate",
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
            embeddingModels: [.deterministic], now: Self.captureNow)
        return (kit, handle, ())
    }

    @discardableResult
    func captureItem(
        body: String, kit: GeniusLocusKit, handle: EstateHandle
    ) async throws -> String {
        let frame = CaptureFrame(
            content: body,
            channel: .typed,
            room: "inbox",
            latticeAnchor: LatticeAnchor.udc("000"),
            addedBy: "test-consolidation",
            embeddingModelID: modelID
        )
        return try await kit.capture(handle, frame, now: Self.captureNow).id
    }

    /// Near-identical bodies (entity-heavy so the extractor yields a rich,
    /// clusterable fingerprint) + clearly distinct bodies.
    let clusterBodies = [
        "Project Falcon deadline moved to March. Falcon deploy target is the staging cluster. Maria owns the Falcon rollout checklist.",
        "Project Falcon deadline moved to March. Falcon deploy target is the staging cluster. Maria owns the Falcon rollout checklist now.",
        "Project Falcon deadline moved to March again. Falcon deploy target is the staging cluster. Maria owns the Falcon rollout checklist.",
        "Project Falcon deadline moved to March. Falcon deploy target remains the staging cluster. Maria owns the Falcon rollout checklist.",
    ]
    let distinctBodies = [
        "Grandmother's lasagna recipe uses fresh basil. The oven runs hot at 400 degrees. Sunday dinners start at six.",
        "The telescope needs a new focuser knob. Jupiter rises after midnight this week. Collimation drifts in cold air.",
    ]

    /// Full pipeline to a consolidated estate: capture → fingerprint lane
    /// → consolidation sweep 91 days later. Returns (kit, handle, aged now).
    func consolidatedEstate(
        bodies: [String]? = nil,
        config: ConsolidationConfig = ConsolidationConfig()
    ) async throws
        -> (GeniusLocusKit, EstateHandle, [String], Date, Int)
    {
        let (kit, handle, _) = try await openEstate()
        var clusterIDs: [String] = []
        for body in bodies ?? clusterBodies {
            clusterIDs.append(try await captureItem(body: body, kit: kit, handle: handle))
        }
        for body in distinctBodies {
            _ = try await captureItem(body: body, kit: kit, handle: handle)
        }
        let now = Date()
        _ = try await kit.fingerprintAllDrawers(handle: handle, now: now)
        let aged = now.addingTimeInterval(91 * 86_400)
        let produced = try await kit.consolidationSweep(
            handle: handle,
            distillFn: GeniusLocusKit.defaultDistillFn,
            now: aged,
            config: config)
        return (kit, handle, clusterIDs, aged, produced)
    }

    /// Fixed clock in epoch milliseconds (1_700_000_000_123), the instant the Rust twins pin.
    let epochNow = Date(timeIntervalSince1970: 1_700_000_000.123)
}
