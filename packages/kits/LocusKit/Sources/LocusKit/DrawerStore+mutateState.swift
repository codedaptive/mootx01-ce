// DrawerStore+mutateState.swift
//
// `mutateState`: Mutate a drawer's state (bits 0-5 of adjectiveBitmap), validating the transition
// against the legal-transition table before any write.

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
    /// Mutate a drawer's state (bits 0-5 of adjectiveBitmap), validating the
    /// transition against the legal-transition table before any write.
    /// Gate refusals throw `LocusKitError.invalidContent` with the gate text
    /// and leave the row and audit table unchanged. Upper adjective axes are preserved.
    public func mutateState(
        drawerId: String,
        to newState: State,
        via verb: RowVerb,
        changedBy: String,
        reason: String? = nil,
        now: Date
    ) async throws {
        let body = try mutateStateBody(drawerId: drawerId, to: newState, via: verb,
                                       changedBy: changedBy, reason: reason, now: now,
                                       isPredecessorFlip: false)
        try await sourceTransaction(isolation: .serializable, now: now, body)
    }
}
