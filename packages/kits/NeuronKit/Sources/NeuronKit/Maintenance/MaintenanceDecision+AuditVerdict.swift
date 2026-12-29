// MaintenanceDecision+AuditVerdict.swift
//
// The audit-chain input `MaintenanceDecision.decide` (MaintenanceDecision.swift) reads.

import Foundation

extension MaintenanceDecision {
    /// The audit-chain monitor's pre-computed verdict for this cycle
    /// (step 0). The actor runs `AuditChainVerifier.verify` (GLK-owned
    /// math) and passes the result in; `nil` means the audit-check cadence
    /// had not elapsed this cycle, so no audit decision is made.
    public struct AuditVerdict: Sendable, Equatable {
        public let valid: Bool
        /// Epoch milliseconds of the first broken entry, when the verifier
        /// supplied one. `nil` falls back to the `"unknown"` stable tag so
        /// a break is never lost and re-detects to the same key.
        public let firstBrokenAtMillis: Int64?
        /// Number of entries `UnifiedAuditLog` rejected at ingress
        /// (content-hash mismatch) while building the snapshot this
        /// verdict is derived from. Ingress rejection means a tampered entry
        /// never reaches the chain walk, so `valid` alone can no longer
        /// surface tampering — `decide` step 0 alerts on this count
        /// independently of `valid`.
        public let rejectedEntryCount: Int
        public init(valid: Bool, firstBrokenAtMillis: Int64?, rejectedEntryCount: Int) {
            self.valid = valid
            self.firstBrokenAtMillis = firstBrokenAtMillis
            self.rejectedEntryCount = rejectedEntryCount
        }
    }
}
