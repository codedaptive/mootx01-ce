// TransferExecutionOutcome.swift
// TransferExecutionOutcome: a transfer-family (CORE-07) contract model, byte-shape-exact from apps/mootx01/Contracts/community-1.1/contract.json.

import Foundation
import AriaMCP

/// Contract: TransferExecutionOutcome.
/// Variants: submitted{jobID} | denied{reason} | failed{reason}
public enum TransferExecutionOutcome: Sendable {
    case submitted(jobID: String)
    case denied(reason: String)
    case failed(reason: String)
}
