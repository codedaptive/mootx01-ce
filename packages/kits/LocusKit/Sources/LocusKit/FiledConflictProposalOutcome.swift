// FiledConflictProposalOutcome.swift
//
// One non-stale filing result inside a successful batch.

import Foundation
import CryptoKit
import MootProductIdentity
import OSLog
import IntellectusLib
import SubstrateKernel
import SubstrateLib
import SubstrateTypes
import PersistenceKit

/// One non-stale filing result inside a successful batch, in request order.
/// Stale is batch-level so a filed result cannot contain a partial stale outcome.
public enum FiledConflictProposalOutcome: Sendable, Equatable {
    case created(Tunnel)
    case existing(Tunnel)
    case settled
}
