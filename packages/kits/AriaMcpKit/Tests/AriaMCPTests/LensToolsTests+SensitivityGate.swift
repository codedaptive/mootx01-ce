// LensToolsTests+SensitivityGate.swift: the sensitivity policy gate on moot_lens_node_motion and moot_estate_map.

import Testing
import Foundation
import GeniusLocusKit
import LocusKit
import NeuronKit
import CognitionKit
import PersistenceKit
import PersistenceKitInMemory
@testable import AriaMCP

extension LensToolsTests {

    // MARK: - Sensitivity policy gate

    /// `moot_lens_node_motion` with a normal-sensitivity drawer succeeds.
    /// Guard: the gate must not block legitimate (normal/elevated) queries.
    ///
    /// `.lensNodeMotion` (AriaV2LensLower.swift) resolves `memory_id` under both
    /// storage spellings (`LocusID.spellings`),
    /// because public ids are lowercase while the estate may hold the native
    /// uppercase UUID form. Do not delete; do not weaken to pass.
    @Test
    func nodeMotionNormalSensitivitySucceeds() async throws {
        let kit = GeniusLocusKit()
        let handle = try await openEstate(
            in: kit, owner: OwnerCredentials(ownerIdentifier: "nm-ok"))
        let dispatcher = ToolDispatcher(kit: kit, handle: handle)
        let drawer = try await captureWithSensitivity(
            kit, handle, content: "normal memory", room: "study", sensitivity: .normal)

        let result = try await dispatcher.dispatch(
            name: "moot_lens_node_motion",
            arguments: .object(["memory_id": .string(drawer.id)]))

        // The rendered text carries no `node_motion:` header (`compactText` is the
        // generic "Computed node motion.", AriaV2LensLower.swift `.lensNodeMotion`), so the check
        // is structural: `data.rowID` and `data.anomaly` are present, and only the
        // `NodeMotionLens.run`/`classify` path populates them. That proves the
        // payload was computed, not just that dispatch succeeded.
        let body = try data(result)
        #expect(body["rowID"] != nil,
                "response must carry the node_motion payload (rowID)")
        #expect(body["anomaly"] != nil,
                "response must carry the node_motion payload (anomaly)")
    }

    /// `moot_lens_node_motion` with a restricted drawer is rejected as not-found.
    /// The gate must treat restricted rows as opaque — callers must not discover
    /// that the row exists (isError true, same as an unknown id).
    ///
    /// `.lensNodeMotion` looks the row up through the caller's filter chain, so
    /// a restricted row is absent and takes the same refusal as an unknown id.
    /// Do not delete; do not weaken to pass.
    @Test
    func nodeMotionRestrictedSensitivityIsNotFound() async throws {
        let kit = GeniusLocusKit()
        let handle = try await openEstate(
            in: kit, owner: OwnerCredentials(ownerIdentifier: "nm-r"))
        let dispatcher = ToolDispatcher(kit: kit, handle: handle)
        let drawer = try await captureWithSensitivity(
            kit, handle, content: "restricted content", room: "vault", sensitivity: .restricted)

        let result = try await dispatcher.dispatch(
            name: "moot_lens_node_motion",
            arguments: .object(["memory_id": .string(drawer.id)]))

        let obj = try #require(result.objectValue)
        #expect(obj["isError"]?.boolValue == true,
                "restricted-sensitivity drawer must be rejected by node_motion gate")
    }

    /// `moot_lens_node_motion` with a secret drawer is rejected as not-found.
    ///
    /// Same lookup as `nodeMotionRestrictedSensitivityIsNotFound` (above): the
    /// secret row is absent under the caller's filter chain and takes the same
    /// refusal as an unknown id. Do not delete; do not weaken to pass.
    @Test
    func nodeMotionSecretSensitivityIsNotFound() async throws {
        let kit = GeniusLocusKit()
        let handle = try await openEstate(
            in: kit, owner: OwnerCredentials(ownerIdentifier: "nm-s"))
        let dispatcher = ToolDispatcher(kit: kit, handle: handle)
        let drawer = try await captureWithSensitivity(
            kit, handle, content: "secret content", room: "vault", sensitivity: .secret)

        let result = try await dispatcher.dispatch(
            name: "moot_lens_node_motion",
            arguments: .object(["memory_id": .string(drawer.id)]))

        let obj = try #require(result.objectValue)
        #expect(obj["isError"]?.boolValue == true,
                "secret-sensitivity drawer must be rejected by node_motion gate")
    }

    /// `moot_lens_node_motion` with an unknown memory_id returns an error
    /// (confirms the gate short-circuits before the audit read).
    @Test func nodeMotionUnknownRowIDIsNotFound() async throws {
        let kit = GeniusLocusKit()
        let handle = try await openEstate(
            in: kit, owner: OwnerCredentials(ownerIdentifier: "nm-x"))
        let dispatcher = ToolDispatcher(kit: kit, handle: handle)

        let result = try await dispatcher.dispatch(
            name: "moot_lens_node_motion",
            arguments: .object(["memory_id": .string(UUID().uuidString)]))

        let obj = try #require(result.objectValue)
        #expect(obj["isError"]?.boolValue == true,
                "unknown memory_id must produce a not-found error")
    }

    /// `moot_estate_map` excludes restricted and secret drawers from wing/room counts.
    /// A wing with ONLY restricted/secret rows must not appear in the output.
    @Test func estateMapExcludesRestrictedAndSecretRows() async throws {
        let kit = GeniusLocusKit()
        let handle = try await openEstate(
            in: kit, owner: OwnerCredentials(ownerIdentifier: "em-sr"))
        let dispatcher = ToolDispatcher(kit: kit, handle: handle)

        // Normal row — must appear in map.
        _ = try await captureWithSensitivity(
            kit, handle, content: "public info", room: "reference", sensitivity: .normal)
        // Restricted row — must NOT appear in map.
        _ = try await captureWithSensitivity(
            kit, handle, content: "restricted info", room: "vault", sensitivity: .restricted)
        // Secret row — must NOT appear in map.
        _ = try await captureWithSensitivity(
            kit, handle, content: "top-secret", room: "vault", sensitivity: .secret)

        let result = try await dispatcher.dispatch(
            name: "moot_estate_map",
            arguments: .object([:]))

        let body = try data(result)
        let rooms = try roomNames(in: body)
        // "vault" room comes from restricted/secret rows only — must be absent.
        #expect(!rooms.contains("vault"),
                "restricted/secret rooms must be excluded from estate_map output")
        // "reference" room comes from the normal row — must be present.
        #expect(rooms.contains("reference"),
                "normal-sensitivity rooms must appear in estate_map output")
    }

    /// `moot_estate_map` with an elevated-sensitivity drawer includes it.
    /// Elevated is within the default ceiling (normal + elevated = bulk-exportable,
    /// AriaV2EstateDiagnostics.swift `map`: `adjectiveSensitivity.isBulkExportable`).
    @Test func estateMapIncludesElevatedSensitivity() async throws {
        let kit = GeniusLocusKit()
        let handle = try await openEstate(
            in: kit, owner: OwnerCredentials(ownerIdentifier: "em-el"))
        let dispatcher = ToolDispatcher(kit: kit, handle: handle)

        _ = try await captureWithSensitivity(
            kit, handle, content: "elevated info", room: "elevated-room", sensitivity: .elevated)

        let result = try await dispatcher.dispatch(
            name: "moot_estate_map",
            arguments: .object([:]))

        let body = try data(result)
        let rooms = try roomNames(in: body)
        #expect(rooms.contains("elevated-room"),
                "elevated-sensitivity drawer must appear in estate_map — within default ceiling")
    }
}
