// Shared test setup for FullLossFixture: the options that choose what its replacement reuses and which key or graph it breaks.
enum ReplacementCredentialReuse {
    case none
    case deviceID
    case signingKey
    case agreementKey
    case signingFromPriorAgreement
}

enum ReplacementRecoveryReuse {
    case none
    case recipientID
    case agreementKey
    case authorizationKey
    case agreementFromPriorAuthorization
    case authorizationFromPriorAgreement
}

enum GlobalKeyCollision: CaseIterable, Sendable {
    case deviceSigningIdentifierWithCurrentRecoveryAgreement
    case deviceSigningBytesWithCurrentRecoveryAuthorization
    case deviceAgreementIdentifierWithCurrentRecoveryAuthorization
    case deviceAgreementBytesWithCurrentRecoveryAgreement
    case recoveryAgreementIdentifierWithPriorDeviceSigning
    case recoveryAgreementBytesWithPriorDeviceAgreement
    case recoveryAuthorizationIdentifierWithPriorDeviceAgreement
    case recoveryAuthorizationBytesWithPriorDeviceSigning
    case recoveryAgreementIdentifierWithReplacementSigning
    case recoveryAgreementBytesWithReplacementSigning
    case recoveryAuthorizationIdentifierWithReplacementAgreement
    case recoveryAuthorizationBytesWithReplacementAgreement
}

enum RecoveryGraphMutation: CaseIterable, Sendable {
    case zeroReplacements
    case twoReplacements
    case missingPriorTombstone
    case extraTombstone
    case survivingOldAuthority
    case survivingOldEnvelope
    case surrogateReceipt
    case reusedGeneration
}
