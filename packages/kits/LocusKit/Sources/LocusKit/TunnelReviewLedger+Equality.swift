// TunnelReviewLedger+Equality.swift
//
// TunnelReviewLedger equality by canonical bytes.

import Foundation

// MARK: - Ledger equality ignores tenant-key bookkeeping order

public extension TunnelReviewLedger {
    static func == (lhs: TunnelReviewLedger, rhs: TunnelReviewLedger) -> Bool {
        // Canonical bytes are the identity — two ledgers are equal iff
        // they serialize identically (covers unknown keys without
        // exposing their storage shape).
        lhs.serialized() == rhs.serialized()
    }
}
