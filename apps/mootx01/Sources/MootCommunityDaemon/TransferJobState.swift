// TransferJobState.swift
// TransferJobState: a transfer-family (CORE-07) contract model, byte-shape-exact from apps/mootx01/Contracts/community-1.1/contract.json.

import Foundation
import AriaMCP

/// Contract: TransferJobState — discriminator "state".
///
/// Variants (from contract.json):
///   queued
///   running{processed?: nonneg-int, total?: nonneg-int}
///   waiting{reason: reason-code}
///   completed{counts: TransferCounts, receipt: nonempty-string}
///   failed{reason: reason-code, partial?: TransferCounts}
///   cancelled{stage: CancellationStage}
///
/// Invariant: when running and both processed and total are present, processed <= total.
public enum TransferJobState: Sendable, Equatable {
    case queued
    case running(processed: Int?, total: Int?)
    case waiting(reason: String)
    case completed(counts: TransferCounts, receipt: String)
    case failed(reason: String, partial: TransferCounts?)
    case cancelled(stage: CancellationStage)
}
