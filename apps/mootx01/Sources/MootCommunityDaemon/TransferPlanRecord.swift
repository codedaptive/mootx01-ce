// TransferPlanRecord.swift
// The transfer coordinator's in-memory plan record, never written to disk.

import Foundation

// MARK: - Persisted plan (in-memory only)

/// An in-memory plan — never written to disk.
///
/// Lives only for the duration between plan and execute (or until the
/// coordinator is deallocated). A restarted coordinator cannot serve stale
/// plans, which is correct: the estate might have changed across the restart.
struct TransferPlanRecord: Sendable {
    enum Kind: Sendable {
        case `import`
        case export
    }
    let kind: Kind
    /// The SHA-256 hex fingerprint of occupied lineage IDs at plan time.
    let estateFingerprint: String
    let executionPermitted: Bool
    /// Source URL for import plans; nil for export plans.
    let sourceURL: URL?
    /// Destination URL for export plans (directory); nil for import plans.
    let destDirURL: URL?
    /// Destination filename for export plans; nil for import plans.
    let destFileName: String?
    /// Scope token for export plans; nil for import plans.
    let scopeToken: String?
    let estimatedTransferCount: Int
    let policyExclusionCount: Int
    let candidateCount: Int
}
