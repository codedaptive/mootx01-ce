// DrawerStore+fileAtomicConflictProposal.swift
//
// `fileAtomicConflictProposal`: File one selected contradiction proposal as a one-element batch
// (LOCUSKIT_SPEC § 5), with the same validation, caller clock and rollback boundary.

import Foundation
import CryptoKit
import MootProductIdentity
import OSLog
import IntellectusLib
import SubstrateKernel
import SubstrateLib
import SubstrateTypes
import PersistenceKit

extension DrawerStore {
    /// File one selected contradiction proposal as a one-element batch
    /// (LOCUSKIT_SPEC § 5), with the same validation, caller clock and rollback boundary.
    public func fileAtomicConflictProposal(
        _ request: AtomicConflictProposalRequest, now: Date
    ) async throws -> AtomicConflictProposalOutcome {
        switch try await fileAtomicConflictProposals([request], now: now) {
        case .stale:
            return .stale
        case .filed(let outcomes):
            switch outcomes[0] {
            case .created(let tunnel): return .created(tunnel)
            case .existing(let tunnel): return .existing(tunnel)
            case .settled: return .settled
            }
        }
    }
}
