// AtomicConflictProposalOutcome.swift
//
// The result of one serializable contradiction filing.

import Foundation
import CryptoKit
import MootProductIdentity
import OSLog
import IntellectusLib
import SubstrateKernel
import SubstrateLib
import SubstrateTypes
import PersistenceKit

/// A serializable contradiction filing has a distinct replay, settlement and
/// creation result.  A settled decision deliberately carries no tunnel id.
public enum AtomicConflictProposalOutcome: Sendable, Equatable {
    case created(Tunnel)
    case existing(Tunnel)
    case settled
    case stale
}
