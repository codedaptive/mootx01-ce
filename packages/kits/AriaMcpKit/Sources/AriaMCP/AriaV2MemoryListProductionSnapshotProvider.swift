// The production memory-list snapshot provider: capture under a stable authorization.
// Row projection is in AriaV2MemoryListProductionSnapshotProvider+Project.swift.

import AriaMCPWire
import Foundation
import GeniusLocusKit
import LocusKit
import PersistenceKit

/// Production bridge from the lower immutable snapshot seam to the v2 memory
/// list provider. The selected surface owns registration, the live
/// authorization authority, and service construction.
public struct AriaV2MemoryListProductionSnapshotProvider: AriaV2MemoryListSnapshotProvider, Sendable {
    public let kit: GeniusLocusKit
    public let handle: EstateHandle
    public let authorizationAuthority: any AriaV2MemoryListAuthorizationAuthority

    public init(
        kit: GeniusLocusKit,
        handle: EstateHandle,
        authorizationAuthority: any AriaV2MemoryListAuthorizationAuthority
    ) {
        self.kit = kit
        self.handle = handle
        self.authorizationAuthority = authorizationAuthority
    }

    public func immutableAuthorizedSnapshot(
        estateID: UUID,
        wing: String,
        room: String?,
        filter: String?,
        authorization: AriaV2MemoryListAuthorization
    ) async throws -> AriaV2MemoryListSnapshot {
        let before = try await checkedAuthorization(estateID: estateID, authorization: authorization)
        guard handle.estateUUID == before.estateID else {
            throw AriaV2MemoryListProductionSnapshotError.handleEstateMismatch
        }

        // Preserve InventorySnapshotError verbatim so the list service can map
        // both row and byte bounds to inventory_too_large without a page.
        let rawSnapshot = try await kit.captureInventorySnapshot(for: handle)

        let afterCapture = try await checkedAuthorization(estateID: estateID, authorization: authorization)
        guard afterCapture == before else {
            throw AriaV2MemoryListProductionSnapshotError.authorizationChanged
        }

        // Decode the complete bounded snapshot before filtering. A corrupt row
        // therefore fails the whole request instead of disappearing from a page.
        let inventory = try LocusInventorySnapshotInterpreter.decode(rawSnapshot)
        // The call's start_date / end_date window is fixed
        // at snapshot capture: a resumed page reads the same rows.
        let window = try await AriaV2EventWindow.window()
        let rows = try inventory.drawers.compactMap { record -> AriaV2MemoryListRow? in
            try project(record, wing: wing, room: room, filter: filter, window: window)
        }

        let beforeReturn = try await checkedAuthorization(estateID: estateID, authorization: authorization)
        guard beforeReturn == before else {
            throw AriaV2MemoryListProductionSnapshotError.authorizationChanged
        }
        return .init(estateID: before.estateID, authorizationGeneration: before.generation, rows: rows)
    }

    private func checkedAuthorization(
        estateID: UUID,
        authorization: AriaV2MemoryListAuthorization
    ) async throws -> AriaV2MemoryListAuthorizationState {
        let state = try await authorizationAuthority.authorizeMemoryList(
            estateID: estateID, authorization: authorization)
        guard state.estateID == estateID,
              state.callerID == authorization.callerID,
              state.contextID == authorization.contextID,
              state.policyVersion == authorization.policyVersion,
              !state.generation.isEmpty else {
            throw AriaV2MemoryListProductionSnapshotError.authorizationMismatch
        }
        return state
    }
}
