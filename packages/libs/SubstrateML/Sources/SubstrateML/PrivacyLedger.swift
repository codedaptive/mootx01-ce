// PrivacyLedger.swift
//
// Part of the tier-ascending query protocol; the overview is in TierAscendingQuery.swift.

import Foundation
import SubstrateTypes

/// Privacy ledger: per-peer cumulative (epsilon, delta) consumed.
/// Refused queries that would exceed budget; reset daily.
public struct PrivacyLedger: Sendable {
    public private(set) var entries: [UUID: (epsilon: Float64, delta: Float64)] = [:]
    public let dailyBudget: DPParameters

    public init(dailyBudget: DPParameters = DPParameters()) {
        self.dailyBudget = dailyBudget
    }

    public func remaining(peer: UUID) -> (epsilon: Float64, delta: Float64) {
        let used = entries[peer] ?? (0, 0)
        return (max(0, dailyBudget.epsilon - used.epsilon),
                max(0, dailyBudget.delta - used.delta))
    }

    public func canConsume(peer: UUID, query: DPParameters) -> Bool {
        let rem = remaining(peer: peer)
        return rem.epsilon >= query.epsilon && rem.delta >= query.delta
    }

    public mutating func consume(peer: UUID, query: DPParameters) {
        var used = entries[peer] ?? (0, 0)
        used.epsilon += query.epsilon
        used.delta += query.delta
        entries[peer] = used
    }

    public mutating func dailyReset() {
        entries.removeAll()
    }
}
