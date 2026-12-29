// MemoryGetTests+NearAnchorPivot.swift: the `near:` pivot door honours the same
// provenance and adjective gates as the by-id door.

import Testing
import Foundation
import GeniusLocusKit
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import ServingLib
@testable import AriaMCP

extension MemoryGetTests {

    // MARK: - near: anchor pivot — the same provenance boundary

    // The by-id door (MemoryGetTests+ContainmentGate.swift) and the pivot door (`near:<uuid>`) must agree.
    // `moot_memory_search` deliberately surfaces a gated row's id with a
    // redacted body, so the UUID needed to pivot is obtainable in ordinary
    // use; without a gate the caller could hand that UUID back as `near:` and
    // receive the protected body's content-derived neighbors — the redaction
    // boundary crossed by a different door.
    //
    /// Guards against a provenance-Secret anchor's body becoming the recall query
    /// verbatim through the `near:` door.
    @Test
    func nearAnchorProvenanceSecretIsReportedNotFound() async throws {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "near-prov-secret")
        let handle = try await openEstate(in: kit, owner: owner)
        let body = "provenance-secret body must not become a near: recall query"
        let drawer = try await seedProvenance(
            body, provenanceSensitivity: .secret, in: handle, kit: kit)

        let dispatcher = ToolDispatcher(kit: kit, handle: handle)
        for (tool, message) in await nearPivotMessages(
            anchorID: drawer.id, dispatcher: dispatcher
        ) {
            guard let message else {
                Issue.record("\(tool): provenance-secret near search must return a compact result")
                continue
            }
            #expect(message.contains("found 0 candidate memories"),
                "\(tool) must admit no rows for a provenance-secret anchor; got: \(message)")
            #expect(!message.contains(body),
                "\(tool) must not leak the withheld body")
        }
    }

    @Test
    func nearAnchorProvenanceRestrictedIsReportedNotFound() async throws {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "near-prov-restricted")
        let handle = try await openEstate(in: kit, owner: owner)
        let body = "provenance-restricted body must not become a near: recall query"
        let drawer = try await seedProvenance(
            body, provenanceSensitivity: .restricted, in: handle, kit: kit)

        let dispatcher = ToolDispatcher(kit: kit, handle: handle)
        for (tool, message) in await nearPivotMessages(
            anchorID: drawer.id, dispatcher: dispatcher
        ) {
            guard let message else {
                Issue.record("\(tool): provenance-restricted near search must return a compact result")
                continue
            }
            #expect(message.contains("found 0 candidate memories"),
                "\(tool) must admit no rows for a provenance-restricted anchor; got: \(message)")
            #expect(!message.contains(body),
                "\(tool) must not leak the withheld body")
        }
    }

    @Test
    func nearAnchorGatedMessageIsByteIdenticalToAbsentIDMessage() async throws {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "near-prov-oracle")
        let handle = try await openEstate(in: kit, owner: owner)
        let dispatcher = ToolDispatcher(kit: kit, handle: handle)

        for tier: LocusKit.Sensitivity in [.restricted, .secret] {
            let drawer = try await seedProvenance(
                "gated body for \(tier)", provenanceSensitivity: tier, in: handle, kit: kit)
            // A UUID that was never filed.
            let absentID = UUID().uuidString

            let gated = await nearPivotMessages(anchorID: drawer.id, dispatcher: dispatcher)
            let absent = await nearPivotMessages(anchorID: absentID, dispatcher: dispatcher)
            for (g, a) in zip(gated, absent) {
                guard let gatedMessage = g.message, let absentMessage = a.message else {
                    Issue.record("\(g.tool)/\(tier): both a gated and an absent anchor must produce an error response")
                    continue
                }
                // The selected-v2 compact result omits the anchor id. A gated anchor
                // and a never-filed id must therefore be byte-identical.
                #expect(
                    gatedMessage == absentMessage,
                    "\(g.tool)/\(tier) message must be byte-identical to the absent-id message")
            }
        }
    }

    @Test
    func nearAnchorProvenanceNormalAndElevatedStillPivot() async throws {
        for tier: LocusKit.Sensitivity in [.normal, .elevated] {
            let kit = GeniusLocusKit()
            let owner = OwnerCredentials(ownerIdentifier: "near-prov-open-\(tier)")
            let handle = try await openEstate(in: kit, owner: owner)
            let drawer = try await seedProvenance(
                "open provenance anchor body pivots normally",
                provenanceSensitivity: tier, in: handle, kit: kit)
            _ = try await seed(
                "open provenance anchor body pivots normally nearby result",
                in: handle, kit: kit)

            let dispatcher = ToolDispatcher(kit: kit, handle: handle)
            for (tool, message) in await nearPivotMessages(
                anchorID: drawer.id, dispatcher: dispatcher
            ) {
                guard let message else {
                    Issue.record("\(tool): admitted near search must return a compact result")
                    continue
                }
                #expect(!message.contains("found 0 candidate memories"),
                    "provenance \(tier) is below the redaction boundary and must still pivot through \(tool); got: \(message)")
            }
        }
    }

    /// The adjective axis (bits 6-11) is gated by the default RecallFrame.
    /// Pinning it here proves the provenance check sits ALONGSIDE the frame gate
    /// rather than replacing it.
    @Test
    func nearAnchorAdjectiveGatedBehaviourIsUnchanged() async throws {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "near-adjective-secret")
        let handle = try await openEstate(in: kit, owner: owner)
        let drawer = try await seed(
            "adjective-secret anchor body", sensitivity: .secret, in: handle, kit: kit)

        let dispatcher = ToolDispatcher(kit: kit, handle: handle)
        for (tool, message) in await nearPivotMessages(
            anchorID: drawer.id, dispatcher: dispatcher
        ) {
            guard let message else {
                Issue.record("\(tool): adjective-gated near search must return a compact result")
                continue
            }
            #expect(message.contains("found 0 candidate memories"),
                "\(tool): adjective-gated anchors must admit no rows; got: \(message)")
        }
    }

    /// Dispatch `near:` through the selected-v2 memory-search door, returning
    /// the compact result or refusal text used by the admission assertions.
    private func nearPivotMessages(
        anchorID: String,
        dispatcher: ToolDispatcher
    ) async -> [(tool: String, message: String?)] {
        var out: [(tool: String, message: String?)] = []
        // Only moot_memory_search takes near: (moot_recall_shaped requires query instead).
        for (tool, args) in [
            ("moot_memory_search", JSONValue.object(["near": .string(anchorID)])),
        ] {
            do {
                let result = try await dispatcher.dispatch(name: tool, arguments: args)
                // A gated near: anchor returns 0 results (not a throw).
                // Capture the compact text so callers can check indistinguishability.
                let compact = result.objectValue?["content"]?.arrayValue?
                    .first?.objectValue?["text"]?.stringValue
                out.append((tool, compact))
            } catch let error as JSONRPCError {
                #expect(error.code == JSONRPCErrorCode.invalidParams,
                    "\(tool) must use the tool-family's standard invalidParams code")
                out.append((tool, error.message))
            } catch {
                out.append((tool, nil))
            }
        }
        return out
    }
}
