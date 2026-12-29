// CommunityCaptureCoordinator+RequireHandle.swift
// The capture coordinator's fail-closed access to the shared estate.

import Foundation
import MootProductIdentity
import OSLog
import GeniusLocusKit

private let log = Logger(subsystem: MootProductIdentity.Logging.subsystem, category: "MootCommunityDaemon.Capture")

extension CommunityCaptureCoordinator {

    // MARK: - Estate access

    /// The shared estate, opened by the host on first use.
    ///
    /// Fail-closed: throws `CommunityDaemonError.estateAbsent` if the record's
    /// database does not exist. The host would create it, and creating the
    /// estate here would bypass the lifecycle `needsCreation` gate:
    /// only the lifecycle `estate_create` endpoint creates.
    ///
    /// Any error from the posture, the storage backend or GeniusLocusKit
    /// propagates to the caller without wrapping — no silent fallback.
    func requireHandle() async throws -> EstateHandle {
        guard host.databaseExists else {
            log.error("capture requireHandle: estate database not found at \(self.estateURL.path, privacy: .public)")
            throw CommunityDaemonError.estateAbsent(estateURL)
        }
        return try await host.handle()
    }
}
