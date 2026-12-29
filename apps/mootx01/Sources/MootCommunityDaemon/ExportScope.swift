// ExportScope.swift
// ExportScope: a transfer-family (CORE-07) contract model, byte-shape-exact from apps/mootx01/Contracts/community-1.1/contract.json.

import Foundation
import AriaMCP

/// Contract: ExportScope — pure record.
/// { scopeToken: nonempty-string, candidateCount: nonneg-int, description: nonempty-string }
public struct ExportScope: Sendable {
    public let scopeToken: String
    public let candidateCount: Int
    public let description: String
}
