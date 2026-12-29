// CommunityReviewCoordinator+RequireHandle.swift
// The review coordinator's fail-closed access to the shared estate.

import Foundation
import MootProductIdentity
import OSLog
import GeniusLocusKit

private let log = Logger(subsystem: MootProductIdentity.Logging.subsystem, category: "MootCommunityDaemon.Review")

extension CommunityReviewCoordinator {

    // MARK: - Estate access

    /// The shared estate handle, opened by the host on first use.
    ///
    /// Fail-closed: throws `CommunityDaemonError.estateAbsent` if the record's
    /// database does not exist, so a review call never creates the estate as
    /// a side effect and the lifecycle `needsCreation` gate holds.
    func requireHandle() async throws -> EstateHandle {
        guard host.databaseExists else {
            log.error("review requireHandle: estate database not found at \(self.estateURL.path, privacy: .public)")
            throw CommunityDaemonError.estateAbsent(estateURL)
        }
        return try await host.handle()
    }
}
