// TransferPlanOutcome.swift
// TransferPlanOutcome: a transfer-family (CORE-07) contract model, byte-shape-exact from apps/mootx01/Contracts/community-1.1/contract.json.

import Foundation
import AriaMCP

/// Contract: TransferPlanOutcome.
/// Variants: planned{plan: TransferPlan} | denied{reason: reason-code} | failed{reason: reason-code}
public enum TransferPlanOutcome: Sendable {
    case planned(plan: TransferPlan)
    /// Denied at the plan stage: caller-supplied input is invalid or policy forbids it.
    /// Distinct from `failed` (unexpected server error) — `denied` means the request
    /// is well-understood and rejected by policy or validation.
    case denied(reason: String)
    case failed(reason: String)
}
