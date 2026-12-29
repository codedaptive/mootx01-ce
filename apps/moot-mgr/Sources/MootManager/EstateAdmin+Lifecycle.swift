// EstateAdmin+Lifecycle.swift
//
// EstateAdmin's lifecycle verbs (quiesce, drain) on a hosted estate.

import Foundation
import MootProductIdentity
import OSLog
import GeniusLocusKit
import LocusKit
import PersistenceKit
import PersistenceKitSQLite
import PersistenceKitInMemory

extension EstateAdmin {
    // MARK: - Lifecycle

    /// Quiesce a hosted estate — stop accepting new work, keep it mounted.
    ///
    /// - Parameter request: The lifecycle request naming the target estate UUID.
    /// - Returns: The result with the post-verb mount state (`quiesced`).
    /// - Throws: `AdminError.unknownEstate` if the UUID is not hosted; a
    ///   `GeniusLocusKitError` if the GLK quiesce fails.
    public func quiesce(_ request: EstateLifecycleRequest) async throws -> EstateAdminResult {
        let prov = try provenance(for: request.estateUUID)
        try await kit.quiesce(prov.handle)
        let state = await kit.mountState(for: prov.handle) ?? .quiesced
        logger.info("quiesced estate \(request.estateUUID, privacy: .public)")
        return EstateAdminResult(ok: true, detail: "quiesced", estateUUID: request.estateUUID, mountState: state.rawValue)
    }

    /// Drain a hosted estate — wait for in-flight work, then quiesce.
    ///
    /// - Parameter request: The lifecycle request naming the target estate UUID.
    /// - Returns: The result with the post-verb mount state (`quiesced`).
    /// - Throws: `AdminError.unknownEstate`; a `GeniusLocusKitError` on failure.
    public func drain(_ request: EstateLifecycleRequest) async throws -> EstateAdminResult {
        let prov = try provenance(for: request.estateUUID)
        try await kit.drain(prov.handle)
        let state = await kit.mountState(for: prov.handle) ?? .quiesced
        logger.info("drained estate \(request.estateUUID, privacy: .public)")
        return EstateAdminResult(ok: true, detail: "drained", estateUUID: request.estateUUID, mountState: state.rawValue)
    }

    /// Resolve a hosted estate's provenance by UUID string, or throw.
    private func provenance(for uuid: String) throws -> Provenance {
        guard let prov = hosted[uuid] else { throw AdminError.unknownEstate(uuid: uuid) }
        return prov
    }
}
