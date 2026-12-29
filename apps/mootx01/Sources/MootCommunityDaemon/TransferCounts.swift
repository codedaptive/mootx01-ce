// TransferCounts.swift
// TransferCounts: a transfer-family (CORE-07) contract model, byte-shape-exact from apps/mootx01/Contracts/community-1.1/contract.json.

import Foundation
import AriaMCP

/// Terminal-state counts. Discriminator: none — pure record.
///
/// Contract: { transferred, skipped, conflicted, excluded, failed: nonneg-int }
public struct TransferCounts: Sendable, Equatable {
    public var transferred: Int
    public var skipped: Int
    public var conflicted: Int
    public var excluded: Int
    public var failed: Int

    public init(transferred: Int = 0, skipped: Int = 0,
                conflicted: Int = 0, excluded: Int = 0, failed: Int = 0) {
        self.transferred = transferred
        self.skipped = skipped
        self.conflicted = conflicted
        self.excluded = excluded
        self.failed = failed
    }
}
