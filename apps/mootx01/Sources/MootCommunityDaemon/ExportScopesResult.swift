// ExportScopesResult.swift
// ExportScopesResult: a transfer-family (CORE-07) contract model, byte-shape-exact from apps/mootx01/Contracts/community-1.1/contract.json.

import Foundation
import AriaMCP

/// Contract: ExportScopes — pure record.
/// { scopes: ExportScope[] }
public struct ExportScopesResult: Sendable {
    public let scopes: [ExportScope]
}
