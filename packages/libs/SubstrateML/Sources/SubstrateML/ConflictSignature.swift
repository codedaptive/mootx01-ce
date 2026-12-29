// ConflictSignature.swift
//
// Part of Deterministic Contradiction Projection v0.1; the overview is in ConflictProjection.swift.

import Foundation
import CryptoKit

/// A source-grounded normalized claim (SUBSTRATEML_SPEC §5.27).
public struct ConflictSignature: Equatable, Sendable {
    public let key: String
    public let dimension: String
    public let value: TypedConflictValue
    public let sourceDrawerID: String
    /// Transaction time (KGFact.filedAt), epoch seconds.
    public let transactionTime: Int64
    public let validity: TemporalBasis
    public let status: ConflictClaimStatus
    public let ruleID: String
    public let ruleVersion: Int
    public let extractorID: String?
    public let evidenceLocator: String?

    public init(
        key: String, dimension: String, value: TypedConflictValue,
        sourceDrawerID: String, transactionTime: Int64,
        validity: TemporalBasis, status: ConflictClaimStatus,
        ruleID: String, ruleVersion: Int,
        extractorID: String? = nil, evidenceLocator: String? = nil
    ) {
        self.key = key
        self.dimension = dimension
        self.value = value
        self.sourceDrawerID = sourceDrawerID
        self.transactionTime = transactionTime
        self.validity = validity
        self.status = status
        self.ruleID = ruleID
        self.ruleVersion = ruleVersion
        self.extractorID = extractorID
        self.evidenceLocator = evidenceLocator
    }

    /// Identity input before hashing, domain-separated by the `dcp1|`
    /// prefix (SUBSTRATEML_SPEC §5.27, Canonical serialization).
    public var stableIDInput: String {
        "dcp1|\(ruleID)@\(ruleVersion)|\(key)|\(dimension)|"
            + "\(value.canonicalBytes)|\(sourceDrawerID)|\(validity.canonicalBytes)"
    }

    /// SHA-256 of `stableIDInput`, lowercase hex.
    public var stableID: String {
        ConflictIdentity.sha256Hex(stableIDInput)
    }
}
