import Foundation
import GeniusLocusKit
import LocusKit
import SubstrateML
import SubstrateTypes
import CognitionKit

extension RecipeEstateReadsFake {
    package func recall(_ handle: EstateHandle, _ frame: LocusKit.RecallFrame, now: Date) async throws -> [Drawer] {
        calls.append("recall(frame): \(handle.estateUUID) \(frame) now: \(now.timeIntervalSince1970)")
        guard let recallFrame else { throw FakeUnscripted(verb: "recall(frame)") }
        return try await recallFrame(handle, frame)
    }

    package func recallTunnels(_ handle: EstateHandle, wing: String, includingRestricted: Bool) async throws -> [Tunnel] {
        calls.append("recallTunnels: \(handle.estateUUID) \(wing) \(includingRestricted)")
        guard let tunnelRead else { throw FakeUnscripted(verb: "recallTunnels") }
        return try await tunnelRead(handle, wing, includingRestricted)
    }

    package func resolveNodeNames(_ handle: EstateHandle, parentNodeIds: [String]) async throws -> [String: (wing: String, room: String)] {
        calls.append("resolveNodeNames: \(handle.estateUUID) \(parentNodeIds)")
        guard let nodeNames else { throw FakeUnscripted(verb: "resolveNodeNames") }
        return try await nodeNames(handle, parentNodeIds)
    }

    package func recall(_ handle: EstateHandle, _ request: GLKRecallRequest, now: Date) async throws -> GLKRecallResult {
        calls.append("recall(request): \(handle.estateUUID) \(request) now: \(now.timeIntervalSince1970)")
        guard let recallRequest else { throw FakeUnscripted(verb: "recall(request)") }
        return try await recallRequest(handle, request)
    }

    package func similarRecall(_ handle: EstateHandle, query: String, limit: Int, filter: LocusKit.Filter) async throws -> [RecallHit] {
        calls.append("similarRecall: \(handle.estateUUID) \(query) \(limit) \(filter)")
        guard let similar else { throw FakeUnscripted(verb: "similarRecall") }
        return try await similar(handle, query, limit, filter)
    }

    package func activeTunnels(in handle: EstateHandle, kinds: Set<TunnelKind>, touching drawerIds: [String], direction: TunnelReadDirection) async throws -> [Tunnel] {
        calls.append("activeTunnels: \(handle.estateUUID) \(kinds) \(drawerIds) \(direction)")
        guard let active else { throw FakeUnscripted(verb: "activeTunnels") }
        return try await active(handle, kinds, drawerIds, direction)
    }

    package func provisionedRecallTuning(for handle: EstateHandle) async throws -> RecallTuningManifest {
        calls.append("provisionedRecallTuning: \(handle.estateUUID)")
        guard let tuning else { throw FakeUnscripted(verb: "provisionedRecallTuning") }
        return try await tuning(handle)
    }

    package func recallAssociations(_ handle: EstateHandle) async throws -> [LocusKit.Association] {
        calls.append("recallAssociations: \(handle.estateUUID)")
        guard let associations else { throw FakeUnscripted(verb: "recallAssociations") }
        return try await associations(handle)
    }

    /// Unscripted, it resolves no branch: the protocol verb cannot throw, so
    /// the call record is how a test sees an unexpected read.
    package func branchHandle(for branchID: BranchID) async -> (any BranchHandle)? {
        calls.append("branchHandle: \(branchID)")
        guard let branches else { return nil }
        return await branches(branchID)
    }
}
