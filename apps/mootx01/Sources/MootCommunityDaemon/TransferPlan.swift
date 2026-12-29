// TransferPlan.swift
// TransferPlan: a transfer-family (CORE-07) contract model, byte-shape-exact from apps/mootx01/Contracts/community-1.1/contract.json.
//
// TRANSFER PLAN INVARIANT (from contract.json):
//   estimatedTransferCount + policyExclusionCount <= candidateCount

import Foundation
import AriaMCP

/// Planning result. Discriminator: none — pure record.
///
/// Contract: TransferPlan fields.
/// Invariant: estimatedTransferCount + policyExclusionCount <= candidateCount.
public struct TransferPlan: Sendable {
    public let format: TransferFormat
    public let candidateCount: Int
    public let conflictCount: Int
    public let invalidCount: Int
    public let policyExclusionCount: Int
    public let estimatedTransferCount: Int
    public let executionPermitted: Bool
    /// Opaque token that binds this plan to the estate state at plan time.
    /// Encode format: "<uuid>:<fingerprint>" — the UUID part is the sidecar
    /// key; the fingerprint is the SHA-256 hex of sorted occupied lineage IDs
    /// at plan time, used to detect stale plans on execute.
    public let planToken: String
}
