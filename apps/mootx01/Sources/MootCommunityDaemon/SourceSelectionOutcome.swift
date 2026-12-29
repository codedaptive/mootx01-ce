// SourceSelectionOutcome.swift
// SourceSelectionOutcome: a transfer-family (CORE-07) contract model, byte-shape-exact from apps/mootx01/Contracts/community-1.1/contract.json.

import Foundation
import AriaMCP

/// Contract: SourceSelectionOutcome.
/// Variants: selected{format: TransferFormat} | denied{reason: reason-code}
public enum SourceSelectionOutcome: Sendable {
    case selected(format: TransferFormat)
    case denied(reason: String)
}
