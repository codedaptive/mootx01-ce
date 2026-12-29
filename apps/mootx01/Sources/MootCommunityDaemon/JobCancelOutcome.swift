// JobCancelOutcome.swift
// JobCancelOutcome: a transfer-family (CORE-07) contract model, byte-shape-exact from apps/mootx01/Contracts/community-1.1/contract.json.

import Foundation
import AriaMCP

/// Contract: JobCancelOutcome.
/// Variants: cancelled{stage} | notFound | alreadyComplete | failed{reason}
public enum JobCancelOutcome: Sendable {
    case cancelled(stage: CancellationStage)
    case notFound
    case alreadyComplete
    case failed(reason: String)
}
