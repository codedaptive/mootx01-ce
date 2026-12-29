// AtomicConflictProposalBatchOutcome.swift
//
// The result of a serializable batch of contradiction filings.

import Foundation
import CryptoKit
import MootProductIdentity
import OSLog
import IntellectusLib
import SubstrateKernel
import SubstrateLib
import SubstrateTypes
import PersistenceKit

/// A serializable batch files every request or none (LOCUSKIT_SPEC § 5).
public enum AtomicConflictProposalBatchOutcome: Sendable, Equatable {
    /// One result per request in input order; empty input needs no transaction.
    case filed([FiledConflictProposalOutcome])
    /// The first stale request's zero-based index; the whole batch rolled back.
    case stale(index: Int)
}
