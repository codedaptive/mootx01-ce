// ExportDestinationOutcome.swift
// ExportDestinationOutcome: a transfer-family (CORE-07) contract model, byte-shape-exact from apps/mootx01/Contracts/community-1.1/contract.json.

import Foundation
import AriaMCP

/// Contract: ExportDestinationOutcome.
/// Variants: selected | denied{reason: reason-code}
public enum ExportDestinationOutcome: Sendable {
    case selected
    case denied(reason: String)
}
