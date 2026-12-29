// CommunityLANCoordinator+Status.swift
// The lan_status and lan_policy endpoints.

import CryptoKit
import Foundation
import MootProductIdentity
import OSLog
import AriaMCP
import LoopbackHTTP
import Synchronization
import ServingLib

#if canImport(Glibc)
import Glibc
#else
import Darwin
#endif

extension CommunityLANCoordinator {
    // MARK: - Endpoint: moot_community_lan_status

    /// Returns the current serving state.
    ///
    /// Always safe to call. Returns .stopped for a fresh coordinator (frozen
    /// policy: serving is never auto-restored on restart). The `endpoint` field
    /// is present only in the `active` state.
    public func status() async -> JSONValue {
        let status = servingState.asLANStatus(bindAddress: bindAddress)
        return status.toJSONValue()
    }

    // MARK: - Endpoint: moot_community_lan_policy

    /// Compute and return LAN eligibility counts.
    ///
    /// Reads the capture ledger file at call time — counts are ALWAYS live,
    /// never cached. This is the same file `CommunityCaptureCoordinator` writes
    /// to (`capture-ledger.json` in the layout directory).
    ///
    /// The function is deliberately non-throwing: if the ledger is missing or
    /// unparseable, both counts are 0 (fail-safe — no estate access required).
    public func policy() async -> JSONValue {
        let (eligible, ineligible) = computeEligibilityCounts()
        return LANPolicy(
            eligibleCount: eligible,
            ineligibleCount: ineligible,
            policyDescription: Self.policyDescription
        ).toJSONValue()
    }
}
