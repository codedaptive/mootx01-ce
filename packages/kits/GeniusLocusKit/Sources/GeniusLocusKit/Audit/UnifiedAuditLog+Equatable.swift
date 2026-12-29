// UnifiedAuditLog+Equatable.swift

import Foundation
import MootProductIdentity
import SubstrateKernel
import OSLog
import SubstrateTypes

// MARK: - Equatable

extension UnifiedAuditLog: Equatable {
    /// Structural equality over the G-Set only. `rejectedEntryCount` is
    /// deliberately excluded: it is per-ingress-operation telemetry, not
    /// CRDT state, and including it would break the convergence property
    /// tests rely on (two logs holding the same entries must compare
    /// equal regardless of how many rejected-entry `add` calls either one
    /// happened to observe on the way there).
    public static func == (lhs: UnifiedAuditLog, rhs: UnifiedAuditLog) -> Bool {
        lhs.entries == rhs.entries
    }
}
