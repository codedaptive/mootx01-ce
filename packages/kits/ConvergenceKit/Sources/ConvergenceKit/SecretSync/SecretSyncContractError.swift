import Foundation

/// Fail-closed errors shared by SecretSync wire contracts and pure validators.
public enum SecretSyncContractError: Error, Sendable, Equatable {
    case invalidDigestLength(actual: Int)
    case emptyValue(field: String)
    case valueTooLarge(field: String)
    case invalidCredentialVersion
    case invalidPolicyEpoch
    case keyRoleReuse
    case selfAuthorizedEnrollment
    case duplicateIdentifier(field: String)
    case emptySet(field: String)
    case missingPredecessor
    case unexpectedPredecessor
    case recoveryRecipientIsRoutineRecipient
    case invalidRecoveryDescriptor
    case invalidCanonicalMagic
    case unsupportedSchemaVersion(UInt16)
    case invalidFieldTag
    case duplicateField(tag: UInt16)
    case nonCanonicalFieldOrder
    case invalidCanonicalDomain
    case domainMismatch
    case tooManyFields
    case fieldTooLarge
    case messageTooLarge
    case truncatedCanonicalBytes
    case trailingCanonicalBytes
}
