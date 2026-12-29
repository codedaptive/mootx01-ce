import Foundation
import PersistenceKit
import PersistenceKitInMemory
import Testing
@testable import AriaMCP
@testable import GeniusLocusKit
@testable import LocusKit

/// A fresh storage did not classify as new, so there is no token to create its
/// estate's current layout with.
private struct NotANewEstateDatabase: Error {
    let state: EstateDatabaseState
}

// File before the wall-clock fingerprint write so its 91-day sweep admits these rows.
private let fixtureCaptureInstant = Date(timeIntervalSince1970: 1_700_000_000)

/// Pins the v2 `moot_memory_get` eligibility rule for absorbed constituents.
///
/// A constituent absorbed into a vague parent carries LocusKit bit 21
/// (`represented_by_vague`) and sits outside the default recall tier, which
/// `BitmapEvaluator.insertDefaults` supplies as `.recallTier(.currentAndVague)`
/// whenever a chain names no tier. The get path names no tier, so the default
/// applies and an absorbed constituent must refuse exactly as a nonexistent id
/// does. A distinct sibling filed alongside the cluster must still be returned,
/// so the refusal cannot be explained by an empty or broken estate.
///
/// The fixture mirrors `ConsolidationCycleTests` in GeniusLocusKit: four
/// near-identical bodies cluster and consolidate, one distinct body does not.
/// The fingerprint lane is written per drawer through the public
/// `writeStructuralFingerprint`, the same call the GeniusLocusKit fixture makes.
@Suite("AriaV2 memory_get refuses absorbed constituents")
struct AriaV2MemoryGetEligibilityTests {

    private static let clusterBodies = [
        "Project Falcon deadline moved to March. Falcon deploy target is the staging cluster. Maria owns the Falcon rollout checklist.",
        "Project Falcon deadline moved to March. Falcon deploy target is the staging cluster. Maria owns the Falcon rollout checklist now.",
        "Project Falcon deadline moved to March again. Falcon deploy target is the staging cluster. Maria owns the Falcon rollout checklist.",
        "Project Falcon deadline moved to March. Falcon deploy target remains the staging cluster. Maria owns the Falcon rollout checklist.",
    ]
    private static let distinctSibling =
        "The telescope needs a new focuser knob. Jupiter rises after midnight this week. Collimation drifts in cold air."
    private static let modelID = "test-model-v1"
    /// The default `ConsolidationConfig` requires drawers older than 90 days;
    /// the sweep runs 91 days after the fingerprint write.
    private static let ninetyOneDays: TimeInterval = 91 * 86_400
    private static let nonexistentID = "00000000-0000-4000-8000-000000000000"
    /// Same pinned bench clock the selected-surface suite uses for dispatch.
    private static let pinnedEnvironment = [
        BenchClock.envKey: "2026-09-08T00:00:00Z",
    ]

    private func openEstate() async throws -> (ToolDispatcher, GeniusLocusKit, EstateHandle) {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "aria-v2-get-eligibility-tests")
        let storage = InMemoryStorage(
            configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        let state = try await EstateDatabaseClassifier.classify(storage: storage)
        guard case .new(let newDatabase) = state else { throw NotANewEstateDatabase(state: state) }
        let params = EstateProvisionParams(
            estateName: "Get Eligibility Estate",
            kind: .glk,
            zoomWindowLow: 1,
            zoomWindowHigh: 10,
            frameworkProfile: "KnowledgeWork",
            syncMode: .none, lifetime: .ephemeral)
        let handle = try await kit.provision(
            newDatabase: newDatabase, storage: storage, owner: owner, params: params, embeddingModels: [.deterministic], now: fixtureCaptureInstant)
        let dispatcher = ToolDispatcher(
            kit: kit,
            handle: handle,
            monitoringControl: nil,
            environment: Self.pinnedEnvironment,
            posture: .live)
        return (dispatcher, kit, handle)
    }

    private func capture(_ body: String, kit: GeniusLocusKit, handle: EstateHandle) async throws -> String {
        try await kit.capture(handle, CaptureFrame(
            content: body,
            channel: .typed,
            room: "get-eligibility",
            latticeAnchor: .udc("000"),
            addedBy: "aria-v2-get-eligibility-tests",
            embeddingModelID: Self.modelID), now: fixtureCaptureInstant).id
    }

    @Test("absorbed constituents refuse as nonexistent ids; the distinct sibling is still returned")
    func absorbedConstituentRefusesLikeNonexistentAndSiblingStillReturned() async throws {
        let (dispatcher, kit, handle) = try await openEstate()

        var clusterIDs: [String] = []
        for body in Self.clusterBodies {
            clusterIDs.append(try await capture(body, kit: kit, handle: handle))
        }
        let siblingID = try await capture(Self.distinctSibling, kit: kit, handle: handle)

        let now = Date()
        for (id, body) in zip(clusterIDs, Self.clusterBodies) {
            try await kit.writeStructuralFingerprint(
                handle: handle, drawerID: id, content: body, now: now)
        }
        try await kit.writeStructuralFingerprint(
            handle: handle, drawerID: siblingID, content: Self.distinctSibling, now: now)

        let report = try await kit.consolidationSweepReport(
            handle: handle,
            distillFn: GeniusLocusKit.consolidationDistillFn,
            now: now.addingTimeInterval(Self.ninetyOneDays))
        #expect(report.newVagueItems == 1, "the four similar bodies consolidate into one vague item")

        // Precondition: the cluster rows carry bit 21. Without it the refusal
        // below would not be a test of absorption.
        let estate = try await kit.estate(for: handle)
        let constituents = try await estate.getDrawers(ids: clusterIDs)
        let allAbsorbed = constituents.allSatisfy(\.representedByVague)
        #expect(constituents.count == clusterIDs.count)
        #expect(allAbsorbed, "every cluster row carries bit 21")

        let missing = try await dispatcher.dispatch(
            name: "moot_memory_get",
            arguments: .object(["memory_id": .string(Self.nonexistentID)]))
        let missingError = missing.objectValue?["structuredContent"]?.objectValue?["error"]
        #expect(missing.objectValue?["isError"] == .bool(true))
        #expect(missingError?.objectValue?["code"] == .string("memory_not_found"))

        for id in clusterIDs {
            let response = try await dispatcher.dispatch(
                name: "moot_memory_get",
                arguments: .object(["memory_id": .string(id)]))
            #expect(response.objectValue?["isError"] == .bool(true),
                    "absorbed constituent \(id) must refuse")
            #expect(response.objectValue?["structuredContent"]?.objectValue?["error"] == missingError,
                    "absorbed constituent \(id) must refuse with the nonexistent-id refusal")
        }

        let sibling = try await dispatcher.dispatch(
            name: "moot_memory_get",
            arguments: .object(["memory_id": .string(siblingID)]))
        #expect(sibling.objectValue?["isError"] != .bool(true),
                "the distinct sibling must still be returned")
        let returned = sibling.objectValue?["structuredContent"]?.objectValue?["data"]?.objectValue?["memories"]?
            .arrayValue?.compactMap { $0.objectValue?["memory_id"]?.stringValue?.lowercased() } ?? []
        #expect(returned == [siblingID.lowercased()])
    }
}
