// JobStatusOutcome.swift
// JobStatusOutcome: a transfer-family (CORE-07) contract model, byte-shape-exact from apps/mootx01/Contracts/community-1.1/contract.json.

import Foundation
import AriaMCP

/// Contract: JobStatusOutcome.
/// Variants: status{jobID, jobState} | notFound | failed{reason}
///
/// Invariant: jobID in result equals jobID in request (echo invariant).
/// Invariant: when state=running, processed <= total (when both present).
public enum JobStatusOutcome: Sendable {
    case status(jobID: String, jobState: TransferJobState)
    case notFound
    case failed(reason: String)
}
