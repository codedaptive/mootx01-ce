import Foundation

public enum FactGroundingRejection: Sendable, Equatable {
    case responseIdentityMismatch
    case sourceDigestMismatch
    case tooManyCandidates
    case emptyField
    case fieldTooLong
    case invalidConfidence
    case evidenceNotFound
    case evidenceOutsideSelectedSpans
    case ambiguousEvidence
    case unsupportedValues
    case duplicate
}
