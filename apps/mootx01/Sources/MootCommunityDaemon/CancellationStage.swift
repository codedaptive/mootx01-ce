// CancellationStage.swift
// CancellationStage: a transfer-family (CORE-07) contract model, byte-shape-exact from apps/mootx01/Contracts/community-1.1/contract.json.
//
// CANCELLATION STAGE VARIANTS:
//   beforeCommit       — cancelled before any write; zero committed records
//   duringCommit{counts} — cancelled mid-write; counts shows what committed
//   afterCommit{counts}  — completed writes, then cancelled; all counts show

import Foundation
import AriaMCP

/// Contract: CancellationStage — discriminator "stage".
///
/// Variants:
///   beforeCommit — no extra fields.
///   duringCommit{counts: TransferCounts}
///   afterCommit{counts: TransferCounts}
public enum CancellationStage: Sendable, Equatable {
    case beforeCommit
    case duringCommit(counts: TransferCounts)
    case afterCommit(counts: TransferCounts)
}
