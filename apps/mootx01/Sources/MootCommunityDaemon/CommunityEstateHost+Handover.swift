// CommunityEstateHost+Handover.swift
// EstateLifecycleAuthority handover steps 3 to 6: stop writes, drain, checkpoint, close.

import Foundation
import MootProductIdentity
import OSLog
import MootDaemonProvider

private let log = Logger(subsystem: MootProductIdentity.Logging.subsystem, category: "MootCommunityDaemon.EstateHost")

extension CommunityEstateHost {

    /// Stop new writes to the estate. Handover step 3.
    ///
    /// This is a no-op: no write-quiescence is wired here, because the daemon is the
    /// sole writer and `DaemonProvider.activate()` calls this before draining.
    public func stopWrites() async throws {
        // No-op. Shutdown order: stopWrites → drain → checkpoint → closeEstate.
    }

    /// Drain in-flight work after writes stop. Handover step 4.
    public func drain() async throws {
        // No-op in this host.
    }

    /// Checkpoint the WAL after draining. Handover step 5.
    public func checkpoint() async throws {
        // No-op here. A TRUNCATE checkpoint so the target provider opens a
        // WAL-empty estate is CommunitySourceEstateAccess.checkpointTruncate().
    }

    /// Close the estate. Handover step 6.
    ///
    /// Closes the estate through the kit (which closes the storage and the
    /// WAL connection) and clears the cached proof. Idempotent; `openEstate()`
    /// afterwards re-opens.
    public func closeEstate() async throws {
        guard let handle = openHandle else { return }
        try await kit.close(handle)
        openHandle = nil
        openStorage = nil
        cachedProof = nil
        log.debug("estate closed: record=\(self.record.name, privacy: .public)")
    }
}
