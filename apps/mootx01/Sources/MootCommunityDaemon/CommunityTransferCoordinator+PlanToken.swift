// CommunityTransferCoordinator+PlanToken.swift
// Plan token parsing, the existing-job lookup and the ISO8601 timestamp.

import CryptoKit
import Foundation
import MootProductIdentity
import OSLog
import AriaMCP
import GeniusLocusKit
import LocusKit
import VaultKit

extension CommunityTransferCoordinator {
    // MARK: - Plan token helpers

    /// Extract the UUID portion of a planToken ("<uuid>:<fingerprint>").
    func extractPlanUUID(_ planToken: String) -> String? {
        let parts = planToken.split(separator: ":", maxSplits: 1)
        guard parts.count == 2 else { return nil }
        return String(parts[0])
    }

    /// Extract the fingerprint portion of a planToken.
    func extractPlanFingerprint(_ planToken: String) -> String {
        let parts = planToken.split(separator: ":", maxSplits: 1)
        guard parts.count == 2 else { return "" }
        return String(parts[1])
    }

    /// Return the jobID if a job with this planToken already exists.
    func existingJobID(for planToken: String) -> String? {
        jobs.first(where: { $0.value.planToken == planToken })?.key
    }

    // MARK: - Utilities

    /// `now` as an ISO8601 string: a job's `created` stamp is the instant of
    /// the execute that queued it (GENIUSLOCUSKIT_SPEC I-8).
    func isoNow(_ now: Date) -> String {
        ISO8601DateFormatter().string(from: now)
    }
}
