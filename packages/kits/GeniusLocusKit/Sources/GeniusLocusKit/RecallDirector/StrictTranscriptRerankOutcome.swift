// StrictTranscriptRerankOutcome.swift — GeniusLocusKit
//
// Part of the retrieval-time cross-encoder stage; CrossEncoderStage.swift's
// header describes the stage.

import Foundation
import CorpusKit
import LocusKit

/// Evidence for the transcript recipe's non-degrading cross-encoder stage.
/// It reports exactly which requirement held or failed for this request.
public struct StrictTranscriptRerankOutcome: Sendable, Equatable {
    public static let policyVersion = "transcript_strict_v1"
    public enum Status: String, Sendable, Equatable { case applied, unavailable }
    public enum Reason: String, Sendable, Equatable {
        case activeEncoderUnavailable
        case activeEncoderMismatch
        case spanSourceUnavailable
        case profileMismatch
        case invalidQueryVector
        case ineligibleTranscript
        case spansUnavailable
        case spansStaleOrMalformed
        case servingStateChanged
        case scorerUnavailable
        case scorerFailed
    }

    public let status: Status
    public let reason: Reason?
    public let encoderModelID: String?
    public let encoderModelVersion: String?
    public let queryDimension: Int?
    public let freshHeadCandidates: Int
    public let scoredHeadCandidates: Int
    /// The classifier receipt, deliberately separate from the Arctic source
    /// encoder row above.
    public let classifierProfileID: String?
    public let classifierModelRevision: String?
    /// The validated fixed recipe limits. They are captured after strict
    /// validation, rather than supplied by an ARIA projection default.
    public let validatedPoolLimit: Int?
    public let validatedHeadLimit: Int?
    public let validatedSpansLimit: Int?
    public let validatedRRFK: Int?
    /// Serving-generation receipt returned with the strict Synapse snapshot.
    public let servingGeneration: Int64?
    /// Every scored head member was checked against its FNV content version.
    public let freshnessVerified: Bool
    /// Version of the eligibility and strict-stage policy that produced this evidence.
    public let policyVersion: String

    public init(
        status: Status, reason: Reason?, encoderModelID: String?,
        encoderModelVersion: String?, queryDimension: Int?,
        freshHeadCandidates: Int, scoredHeadCandidates: Int,
        classifierProfileID: String? = nil,
        classifierModelRevision: String? = nil,
        validatedPoolLimit: Int? = nil, validatedHeadLimit: Int? = nil,
        validatedSpansLimit: Int? = nil, validatedRRFK: Int? = nil,
        servingGeneration: Int64? = nil, freshnessVerified: Bool = false,
        policyVersion: String = Self.policyVersion
    ) {
        self.status = status
        self.reason = reason
        self.encoderModelID = encoderModelID
        self.encoderModelVersion = encoderModelVersion
        self.queryDimension = queryDimension
        self.freshHeadCandidates = freshHeadCandidates
        self.scoredHeadCandidates = scoredHeadCandidates
        self.classifierProfileID = classifierProfileID
        self.classifierModelRevision = classifierModelRevision
        self.validatedPoolLimit = validatedPoolLimit
        self.validatedHeadLimit = validatedHeadLimit
        self.validatedSpansLimit = validatedSpansLimit
        self.validatedRRFK = validatedRRFK
        self.servingGeneration = servingGeneration
        self.freshnessVerified = freshnessVerified
        self.policyVersion = policyVersion
    }
}
