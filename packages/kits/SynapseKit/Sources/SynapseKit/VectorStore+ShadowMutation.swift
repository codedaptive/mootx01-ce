// VectorStore+ShadowMutation.swift
//
// The shadow mutation boundary: `withShadowMutationTransaction` and the
// `_sessionRows` gate its participants pass through. The participants that run
// inside it (begin, publish, clear and abandon) are in
// VectorStore/VectorStore+ShadowParticipants.swift; the post-commit application
// of the session's effects is in VectorStore/VectorStore+ShadowMutationEffects.swift
// (`_applyShadowMutationEffects`).

import Foundation
import PersistenceKit
import Synchronization

extension VectorStore {

    /// Run shadow participants and caller-owned row mutations in one serializable
    /// transaction. Call outside any transaction on this Storage. The rows accept
    /// inherited body tasks, but refuse detached, overlapping and post-close use.
    /// After publishing a registry, call `publishResidentIndex()` and then
    /// `rebuildHNSWIndex(for:)` for each published model outside the boundary.
    public func withShadowMutationTransaction<T: Sendable>(
        _ body: @Sendable (any RowStore) async throws -> T
    ) async throws -> T {
        guard ShadowMutationSession.token == nil else {
            throw SynapseKitError.storeUnavailable(ShadowMutationAdmission.busyDetail)
        }
        guard let controller = shadowAdmission else {
            throw SynapseKitError.storeUnavailable("shadow mutation transaction needs a reference-type Storage")
        }
        try controller.checkAvailable()
        try await _observeCommittedChangesWithAddresses()
        let session = ShadowMutationSession(controller: controller)
        let bodyError = Mutex<(any Error)?>(nil)
        let boundaryError = Mutex<(any Error)?>(nil)
        let closeProbe = sessionCloseProbe
        defer {
            controller.leaveExclusive(session)
            _scheduleCommitWorker()
        }
        do {
            let value = try await ShadowMutationSession.$token.withValue(session) {
                try await storage.transaction(isolation: .serializable) { txn in
                    do { try controller.enterExclusive(session) }
                    catch {
                        boundaryError.withLock { $0 = error }
                        throw error
                    }
                    let result: Result<T, any Error>
                    do {
                        result = .success(try await body(ShadowMutationRows(
                            owner: self, session: session, underlying: txn.rowStore)))
                    } catch {
                        bodyError.withLock { $0 = error }
                        result = .failure(error)
                    }
                    let closeError = await session.close(probe: closeProbe)
                    if case .failure(let error) = result { throw error }
                    if let closeError {
                        boundaryError.withLock { $0 = closeError }
                        throw closeError
                    }
                    return try result.get()
                }
            }
            // No suspension separates committed effects, the revision fence and
            // exclusive release. Receipt can run during PK but cannot install.
            _applyShadowMutationEffects(session.effects)
            residentRevision.bump()
            return value
        } catch {
            if let error = bodyError.withLock({ $0 }) { throw error }
            if let error = boundaryError.withLock({ $0 }) { throw error }
            throw SynapseKitError.storeUnavailable(String(describing: error))
        }
    }

    func _setSessionCloseProbeForTesting(_ probe: (@Sendable () -> Void)?) {
        sessionCloseProbe = probe
    }

    func _sessionRows(_ rows: any RowStore) throws -> ShadowMutationRows {
        guard let rows = rows as? ShadowMutationRows else {
            throw SynapseKitError.invalidPayload("rows do not belong to this store's shadow mutation session")
        }
        try rows.session.enter(participant: true)
        guard rows.owner === self else {
            rows.session.exit()
            try rows.session.refuseParticipant("rows do not belong to this store's shadow mutation session")
        }
        return rows
    }
}
